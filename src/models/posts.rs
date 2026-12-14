use std::collections::HashMap;

use loco_rs::{model::query, prelude::*};
use sea_orm::{JoinType, QueryOrder, QuerySelect, RelationTrait, Select};
use serde::Deserialize;

pub use super::_entities::posts::{self, ActiveModel, Column, Entity, Model};
use super::{
    _entities::post_tags as post_tags_entity, field_error, post_tags, save_error, tags, uploads,
};

pub type Posts = Entity;

/// Tags and covers for a batch of posts, keyed by post id / upload id.
pub struct PostRelations {
    pub tags: HashMap<i64, Vec<tags::Model>>,
    pub covers: HashMap<i64, uploads::Model>,
}

impl PostRelations {
    pub fn tags_for(&self, post: &Model) -> &[tags::Model] {
        self.tags.get(&post.id).map_or(&[], Vec::as_slice)
    }

    pub fn cover_for(&self, post: &Model) -> Option<&uploads::Model> {
        post.cover_id.and_then(|id| self.covers.get(&id))
    }
}

pub const DRAFT: &str = "draft";
pub const PUBLISHED: &str = "published";
const SLUG_MAX: usize = 100;

/// What the dashboard sends to create or update a post.
#[derive(Debug, Deserialize)]
pub struct PostParams {
    pub title: String,
    /// Omit to derive from the title (create) or keep the current slug (update).
    pub slug: Option<String>,
    pub excerpt: Option<String>,
    pub body_md: String,
    /// Upload `pid` of the cover image.
    pub cover: Option<Uuid>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Validate, Deserialize)]
pub struct Validator {
    #[validate(length(min = 1, max = 200, message = "Title must be 1-200 characters."))]
    pub title: String,
    #[validate(custom(function = "validate_slug"))]
    pub slug: String,
    #[validate(custom(function = "validate_status"))]
    pub status: String,
}

fn validate_slug(slug: &str) -> Result<(), validator::ValidationError> {
    let ok = !slug.is_empty()
        && slug.len() <= SLUG_MAX
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--");
    if ok {
        Ok(())
    } else {
        Err(validator::ValidationError::new("slug")
            .with_message("Use lowercase letters, digits and single hyphens.".into()))
    }
}

fn validate_status(status: &str) -> Result<(), validator::ValidationError> {
    if status == DRAFT || status == PUBLISHED {
        Ok(())
    } else {
        Err(validator::ValidationError::new("status"))
    }
}

impl Validatable for ActiveModel {
    fn validator(&self) -> Box<dyn Validate> {
        Box::new(Validator {
            title: self.title.as_ref().to_owned(),
            slug: self.slug.as_ref().to_owned(),
            status: self.status.as_ref().to_owned(),
        })
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        self.validate()?;
        let mut this = self;
        if insert {
            this.pid = Set(Uuid::new_v4());
        } else if this.updated_at.is_unchanged() {
            this.updated_at = Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

fn clean_excerpt(excerpt: Option<&String>) -> Option<String> {
    excerpt
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
}

async fn resolve_cover<C: ConnectionTrait>(
    db: &C,
    cover: Option<Uuid>,
) -> ModelResult<Option<i64>> {
    match cover {
        None => Ok(None),
        Some(pid) => match uploads::Model::find_by_pid(db, pid).await {
            Ok(upload) => Ok(Some(upload.id)),
            Err(ModelError::EntityNotFound) => {
                Err(field_error("cover", "not_found", "Cover image not found."))
            }
            Err(err) => Err(err),
        },
    }
}

async fn slug_taken<C: ConnectionTrait>(db: &C, slug: &str) -> ModelResult<bool> {
    Ok(posts::Entity::find()
        .filter(Column::Slug.eq(slug))
        .count(db)
        .await?
        > 0)
}

/// Slug derived from `title`, suffixed `-2`, `-3`, ... until free. The unique
/// index still guards against a concurrent insert taking it first.
async fn unique_slug_from_title<C: ConnectionTrait>(db: &C, title: &str) -> ModelResult<String> {
    let mut base = super::slugify(title, SLUG_MAX - 4);
    if base.is_empty() {
        // e.g. a title with no Latin-transliterable characters
        let id = Uuid::new_v4().simple().to_string();
        base = format!("post-{}", &id[..8]);
    }
    let mut candidate = base.clone();
    let mut n = 2;
    while slug_taken(db, &candidate).await? {
        candidate = format!("{base}-{n}");
        n += 1;
    }
    Ok(candidate)
}

impl Model {
    /// # Errors
    /// `EntityNotFound` if there is no such post.
    pub async fn find_by_pid(db: &DatabaseConnection, pid: Uuid) -> ModelResult<Self> {
        posts::Entity::find()
            .filter(Column::Pid.eq(pid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// # Errors
    /// `EntityNotFound` if there is no published post with this slug.
    pub async fn find_published_by_slug(db: &DatabaseConnection, slug: &str) -> ModelResult<Self> {
        posts::Entity::find()
            .filter(Column::Slug.eq(slug))
            .filter(Column::Status.eq(PUBLISHED))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// Every post, drafts included, most recently edited first (for draft preview).
    ///
    /// # Errors
    /// On a database error.
    pub async fn all_for_preview(db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Ok(posts::Entity::find()
            .order_by_desc(Column::UpdatedAt)
            .all(db)
            .await?)
    }

    /// Published posts, newest first; optionally only those tagged `tag` (a tag slug).
    ///
    /// # Errors
    /// On a database error.
    pub async fn published_page(
        db: &DatabaseConnection,
        tag: Option<&str>,
        pagination: &query::PaginationQuery,
    ) -> Result<query::PageResponse<Self>> {
        let mut select = posts::Entity::find()
            .filter(Column::Status.eq(PUBLISHED))
            .order_by_desc(Column::PublishedAt)
            .order_by_desc(Column::Id);
        if let Some(tag) = tag {
            select = select
                .join(JoinType::InnerJoin, posts::Relation::PostTags.def())
                .join(JoinType::InnerJoin, post_tags_entity::Relation::Tags.def())
                .filter(tags::Column::Slug.eq(tag));
        }
        query::paginate(db, select, None, pagination).await
    }

    /// Every post for the dashboard, most recently edited first.
    ///
    /// # Errors
    /// On a database error.
    pub async fn admin_page(
        db: &DatabaseConnection,
        status: Option<&str>,
        search: Option<&str>,
        pagination: &query::PaginationQuery,
    ) -> Result<query::PageResponse<Self>> {
        let mut select: Select<Entity> = posts::Entity::find().order_by_desc(Column::UpdatedAt);
        if let Some(status) = status {
            select = select.filter(Column::Status.eq(status));
        }
        if let Some(search) = search.map(str::trim).filter(|s| !s.is_empty()) {
            let escaped = search
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            select = select.filter(Column::Title.ilike(format!("%{escaped}%")));
        }
        query::paginate(db, select, None, pagination).await
    }

    /// Creates a draft owned by `author_id`, with its tags, in one transaction.
    ///
    /// # Errors
    /// Validation errors (400), a duplicate slug (409), or a database error.
    pub async fn create_draft(
        db: &DatabaseConnection,
        author_id: i64,
        params: &PostParams,
    ) -> ModelResult<Self> {
        let txn = db.begin().await?;
        let cover_id = resolve_cover(&txn, params.cover).await?;
        let slug = match params
            .slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(slug) => slug.to_string(),
            None => unique_slug_from_title(&txn, &params.title).await?,
        };
        let post = ActiveModel {
            title: Set(params.title.trim().to_string()),
            slug: Set(slug),
            excerpt: Set(clean_excerpt(params.excerpt.as_ref())),
            body_md: Set(params.body_md.clone()),
            status: Set(DRAFT.to_string()),
            published_at: Set(None),
            author_id: Set(author_id),
            cover_id: Set(cover_id),
            ..Default::default()
        }
        .insert(&txn)
        .await
        .map_err(save_error)?;
        let tags = tags::Model::find_or_create_by_names(&txn, &params.tags).await?;
        let tag_ids: Vec<i64> = tags.iter().map(|t| t.id).collect();
        post_tags::Model::replace_for_post(&txn, post.id, &tag_ids).await?;
        txn.commit().await?;
        Ok(post)
    }

    /// Tags and covers for a page of posts in two queries, instead of two per post.
    ///
    /// # Errors
    /// On a database error.
    pub async fn load_related(
        db: &DatabaseConnection,
        posts: &[Self],
    ) -> ModelResult<PostRelations> {
        let ids: Vec<i64> = posts.iter().map(|p| p.id).collect();
        let cover_ids: Vec<i64> = posts.iter().filter_map(|p| p.cover_id).collect();
        let tags = post_tags::Model::tags_by_post(db, &ids).await?;
        let covers = if cover_ids.is_empty() {
            HashMap::new()
        } else {
            uploads::Entity::find()
                .filter(uploads::Column::Id.is_in(cover_ids))
                .all(db)
                .await?
                .into_iter()
                .map(|u| (u.id, u))
                .collect()
        };
        Ok(PostRelations { tags, covers })
    }

    /// This post's tags, by name.
    ///
    /// # Errors
    /// On a database error.
    pub async fn tags(&self, db: &DatabaseConnection) -> ModelResult<Vec<tags::Model>> {
        Ok(post_tags::Model::tags_by_post(db, &[self.id])
            .await?
            .remove(&self.id)
            .unwrap_or_default())
    }

    /// The cover image, if one is set.
    ///
    /// # Errors
    /// On a database error.
    pub async fn cover(&self, db: &DatabaseConnection) -> ModelResult<Option<uploads::Model>> {
        match self.cover_id {
            None => Ok(None),
            Some(id) => Ok(uploads::Entity::find_by_id(id).one(db).await?),
        }
    }
}

impl ActiveModel {
    /// Applies an edit. The slug stays put unless `params.slug` is given, and
    /// can't change once the post has been published (it would break links).
    ///
    /// # Errors
    /// Validation errors (400), a duplicate slug (409), or a database error.
    pub async fn apply(
        mut self,
        db: &DatabaseConnection,
        params: &PostParams,
    ) -> ModelResult<Model> {
        let txn = db.begin().await?;
        if let Some(slug) = params
            .slug
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let was_published = self.published_at.as_ref().is_some();
            if was_published && slug != self.slug.as_ref() {
                return Err(field_error(
                    "slug",
                    "locked",
                    "The slug can't change after the post has been published.",
                ));
            }
            self.slug = Set(slug.to_string());
        }
        self.title = Set(params.title.trim().to_string());
        self.excerpt = Set(clean_excerpt(params.excerpt.as_ref()));
        self.body_md = Set(params.body_md.clone());
        self.cover_id = Set(resolve_cover(&txn, params.cover).await?);
        let post = self.update(&txn).await.map_err(save_error)?;
        let tags = tags::Model::find_or_create_by_names(&txn, &params.tags).await?;
        let tag_ids: Vec<i64> = tags.iter().map(|t| t.id).collect();
        post_tags::Model::replace_for_post(&txn, post.id, &tag_ids).await?;
        txn.commit().await?;
        Ok(post)
    }

    /// Publishes the post. `published_at` is set on the first publish only, so
    /// unpublishing and republishing keeps the original date.
    ///
    /// # Errors
    /// On a database error.
    pub async fn publish(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        if self.published_at.as_ref().is_none() {
            self.published_at = Set(Some(chrono::Utc::now().into()));
        }
        self.status = Set(PUBLISHED.to_string());
        self.update(db).await.map_err(save_error)
    }

    /// Moves the post back to draft; it disappears from the next site build.
    ///
    /// # Errors
    /// On a database error.
    pub async fn unpublish(mut self, db: &DatabaseConnection) -> ModelResult<Model> {
        self.status = Set(DRAFT.to_string());
        self.update(db).await.map_err(save_error)
    }
}
