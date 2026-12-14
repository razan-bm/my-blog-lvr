#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;

mod m20261214_085527_tags;
mod m20261214_085842_uploads;
mod m20261214_085937_posts;
mod m20261214_090030_post_tags;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20261214_085527_tags::Migration),
            Box::new(m20261214_085842_uploads::Migration),
            Box::new(m20261214_085937_posts::Migration),
            Box::new(m20261214_090030_post_tags::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
