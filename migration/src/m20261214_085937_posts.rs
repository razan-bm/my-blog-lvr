use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "posts",
            &[
                ("id", ColType::PkAuto),
                ("pid", ColType::UuidUniq),
                ("title", ColType::String),
                ("slug", ColType::StringUniq),
                ("excerpt", ColType::TextNull),
                ("body_md", ColType::Text),
                ("status", ColType::String),
                ("published_at", ColType::TimestampWithTimeZoneNull),
            ],
            &[("user", "author_id"), ("upload?", "cover_id")],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "posts").await
    }
}
