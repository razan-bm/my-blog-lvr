use std::collections::BTreeMap;

use loco_rs::prelude::*;
use sea_orm::{FromQueryResult, JoinType, QueryOrder, QuerySelect, RelationTrait};

pub use super::_entities::tags::{self, ActiveModel, Column, Entity, Model};
use super::{_entities::post_tags, posts};

pub type Tags = Entity;

/// A tag with how many published posts use it.
#[derive(Debug, FromQueryResult)]
pub struct TagCount {
    pub name: String,
    pub slug: String,
    pub post_count: i64,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if !insert && self.updated_at.is_unchanged() {
            let mut this = self;
            this.updated_at = sea_orm::ActiveValue::Set(chrono::Utc::now().into());
            Ok(this)
        } else {
            Ok(self)
        }
    }
}

impl Model {
    /// Returns the tags for `names`, creating missing ones. Names that slug to
    /// the same value collapse into one tag; the first spelling wins.
    ///
    /// # Errors
    /// On a database error.
    pub async fn find_or_create_by_names<C: ConnectionTrait>(
        db: &C,
        names: &[String],
    ) -> ModelResult<Vec<Self>> {
        let mut by_slug: BTreeMap<String, String> = BTreeMap::new();
        for name in names {
            let name = name.trim();
            let slug = super::slugify(name, 60);
            if !slug.is_empty() {
                by_slug.entry(slug).or_insert_with(|| name.to_string());
            }
        }
        if by_slug.is_empty() {
            return Ok(vec![]);
        }

        // ON CONFLICT DO NOTHING keeps this safe if two saves create the same tag at once
        for (slug, name) in &by_slug {
            tags::Entity::insert(ActiveModel {
                name: Set(name.clone()),
                slug: Set(slug.clone()),
                ..Default::default()
            })
            .on_conflict_do_nothing_on([Column::Slug])
            .exec_without_returning(db)
            .await?;
        }

        Ok(tags::Entity::find()
            .filter(Column::Slug.is_in(by_slug.into_keys()))
            .order_by_asc(Column::Name)
            .all(db)
            .await?)
    }

    /// All tags, alphabetically (the dashboard's tag picker).
    ///
    /// # Errors
    /// On a database error.
    pub async fn all_sorted(db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Ok(tags::Entity::find()
            .order_by_asc(Column::Name)
            .all(db)
            .await?)
    }

    /// Tags used by at least one published post, with counts.
    ///
    /// # Errors
    /// On a database error.
    pub async fn published_with_counts(db: &DatabaseConnection) -> ModelResult<Vec<TagCount>> {
        Ok(tags::Entity::find()
            .select_only()
            .column(Column::Name)
            .column(Column::Slug)
            .column_as(post_tags::Column::Id.count(), "post_count")
            .join(JoinType::InnerJoin, tags::Relation::PostTags.def())
            .join(JoinType::InnerJoin, post_tags::Relation::Posts.def())
            .filter(posts::Column::Status.eq(posts::PUBLISHED))
            .group_by(Column::Id)
            .order_by_asc(Column::Name)
            .into_model::<TagCount>()
            .all(db)
            .await?)
    }
}
