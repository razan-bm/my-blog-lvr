use sea_orm::prelude::{DateTimeWithTimeZone, Uuid};
use ts_rs::TS;

use super::{
    tags::TagDto,
    uploads::{ImageDto, UploadDto},
};
use crate::models::{posts, tags, uploads};

/// A post as the dashboard sees it: everything, including drafts.
#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct PostDto {
    #[ts(type = "string")]
    pub pid: Uuid,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub body_md: String,
    pub status: String,
    #[ts(type = "string | null")]
    pub published_at: Option<DateTimeWithTimeZone>,
    pub cover: Option<UploadDto>,
    pub tags: Vec<TagDto>,
    #[ts(type = "string")]
    pub created_at: DateTimeWithTimeZone,
    #[ts(type = "string")]
    pub updated_at: DateTimeWithTimeZone,
}

impl PostDto {
    pub fn new(p: &posts::Model, tags: &[tags::Model], cover: Option<&uploads::Model>) -> Self {
        Self {
            pid: p.pid,
            title: p.title.clone(),
            slug: p.slug.clone(),
            excerpt: p.excerpt.clone(),
            body_md: p.body_md.clone(),
            status: p.status.clone(),
            published_at: p.published_at,
            cover: cover.map(UploadDto::from),
            tags: tags.iter().map(TagDto::from).collect(),
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

/// A published post in a list on the public site (no body).
#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct PostSummaryDto {
    pub slug: String,
    pub title: String,
    pub excerpt: Option<String>,
    #[ts(type = "string")]
    pub published_at: Option<DateTimeWithTimeZone>,
    pub cover: Option<ImageDto>,
    pub tags: Vec<TagDto>,
}

impl PostSummaryDto {
    pub fn new(p: &posts::Model, tags: &[tags::Model], cover: Option<&uploads::Model>) -> Self {
        Self {
            slug: p.slug.clone(),
            title: p.title.clone(),
            excerpt: p.excerpt.clone(),
            published_at: p.published_at,
            cover: cover.map(ImageDto::from),
            tags: tags.iter().map(TagDto::from).collect(),
        }
    }
}

/// A single published post on the public site.
#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct PostDetailDto {
    pub slug: String,
    pub title: String,
    pub excerpt: Option<String>,
    pub body_md: String,
    #[ts(type = "string")]
    pub published_at: Option<DateTimeWithTimeZone>,
    #[ts(type = "string")]
    pub updated_at: DateTimeWithTimeZone,
    pub cover: Option<ImageDto>,
    pub tags: Vec<TagDto>,
}

impl PostDetailDto {
    pub fn new(p: &posts::Model, tags: &[tags::Model], cover: Option<&uploads::Model>) -> Self {
        Self {
            slug: p.slug.clone(),
            title: p.title.clone(),
            excerpt: p.excerpt.clone(),
            body_md: p.body_md.clone(),
            published_at: p.published_at,
            updated_at: p.updated_at,
            cover: cover.map(ImageDto::from),
            tags: tags.iter().map(TagDto::from).collect(),
        }
    }
}
