use ts_rs::TS;

use crate::models::tags;

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct TagDto {
    pub name: String,
    pub slug: String,
}

impl From<&tags::Model> for TagDto {
    fn from(t: &tags::Model) -> Self {
        Self {
            name: t.name.clone(),
            slug: t.slug.clone(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct TagCountDto {
    pub name: String,
    pub slug: String,
    #[ts(type = "number")]
    pub post_count: i64,
}

impl From<tags::TagCount> for TagCountDto {
    fn from(t: tags::TagCount) -> Self {
        Self {
            name: t.name,
            slug: t.slug,
            post_count: t.post_count,
        }
    }
}
