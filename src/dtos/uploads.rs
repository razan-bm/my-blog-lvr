use sea_orm::prelude::{DateTimeWithTimeZone, Uuid};
use ts_rs::TS;

use crate::models::uploads;

/// Site-relative URL for a stored file; the static build copies `/media` alongside the HTML.
pub fn media_url(upload: &uploads::Model) -> String {
    format!("/{}", upload.path)
}

#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct UploadDto {
    #[ts(type = "string")]
    pub pid: Uuid,
    pub url: String,
    pub filename: String,
    pub mime: String,
    #[ts(type = "number")]
    pub size: i64,
    pub alt: Option<String>,
    #[ts(type = "string")]
    pub created_at: DateTimeWithTimeZone,
}

impl From<&uploads::Model> for UploadDto {
    fn from(u: &uploads::Model) -> Self {
        Self {
            pid: u.pid,
            url: media_url(u),
            filename: u.filename.clone(),
            mime: u.mime.clone(),
            size: u.size,
            alt: u.alt.clone(),
            created_at: u.created_at,
        }
    }
}

/// The part of an upload the public site needs.
#[derive(serde::Serialize, serde::Deserialize, TS)]
pub struct ImageDto {
    pub url: String,
    pub alt: Option<String>,
}

impl From<&uploads::Model> for ImageDto {
    fn from(u: &uploads::Model) -> Self {
        Self {
            url: media_url(u),
            alt: u.alt.clone(),
        }
    }
}
