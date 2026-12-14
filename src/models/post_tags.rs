use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::QueryOrder;

pub use super::_entities::post_tags::{self, ActiveModel, Column, Entity, Model};
use super::tags;

pub type PostTags = Entity;

impl ActiveModelBehavior for ActiveModel {}

impl Model {
    /// Replaces a post's tags with `tag_ids`. Run it inside the post's transaction.
    ///
    /// # Errors
    /// On a database error.
    pub async fn replace_for_post<C: ConnectionTrait>(
        db: &C,
        post_id: i64,
        tag_ids: &[i64],
    ) -> ModelResult<()> {
        post_tags::Entity::delete_many()
            .filter(Column::PostId.eq(post_id))
            .exec(db)
            .await?;
        if tag_ids.is_empty() {
            return Ok(());
        }
        post_tags::Entity::insert_many(tag_ids.iter().map(|tag_id| ActiveModel {
            post_id: Set(post_id),
            tag_id: Set(*tag_id),
            ..Default::default()
        }))
        .exec_without_returning(db)
        .await?;
        Ok(())
    }

    /// Tags for each of `post_ids` in one query, keyed by post id, sorted by name.
    ///
    /// # Errors
    /// On a database error.
    pub async fn tags_by_post<C: ConnectionTrait>(
        db: &C,
        post_ids: &[i64],
    ) -> ModelResult<HashMap<i64, Vec<tags::Model>>> {
        let rows = post_tags::Entity::find()
            .filter(Column::PostId.is_in(post_ids.iter().copied()))
            .find_also_related(tags::Entity)
            .order_by_asc(tags::Column::Name)
            .all(db)
            .await?;
        let mut map: HashMap<i64, Vec<tags::Model>> = HashMap::new();
        for (link, tag) in rows {
            if let Some(tag) = tag {
                map.entry(link.post_id).or_default().push(tag);
            }
        }
        Ok(map)
    }
}
