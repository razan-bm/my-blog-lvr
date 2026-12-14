use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "post_tags",
            &[("id", ColType::PkAuto)],
            &[("post", ""), ("tag", "")],
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_post_tags_post_id_tag_id")
                .table(Alias::new("post_tags"))
                .col(Alias::new("post_id"))
                .col(Alias::new("tag_id"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "post_tags").await
    }
}
