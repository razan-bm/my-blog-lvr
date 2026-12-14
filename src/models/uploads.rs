use std::path::Path;

use axum::body::Bytes;
use loco_rs::prelude::*;
use sea_orm::QueryOrder;

pub use super::_entities::uploads::{self, ActiveModel, Column, Entity, Model};
use super::field_error;

pub type Uploads = Entity;

pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// Detects the image type from its magic bytes; the client's Content-Type isn't trusted.
fn sniff_image(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("image/png", "png"))
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(("image/jpeg", "jpg"))
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(("image/gif", "gif"))
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(("image/webp", "webp"))
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && &bytes[8..12] == b"avif" {
        Some(("image/avif", "avif"))
    } else {
        None
    }
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        let mut this = self;
        if insert {
            if this.pid.is_not_set() {
                this.pid = Set(Uuid::new_v4());
            }
        } else if this.updated_at.is_unchanged() {
            this.updated_at = Set(chrono::Utc::now().into());
        }
        Ok(this)
    }
}

impl Model {
    /// # Errors
    /// `EntityNotFound` if there is no such upload.
    pub async fn find_by_pid<C: ConnectionTrait>(db: &C, pid: Uuid) -> ModelResult<Self> {
        uploads::Entity::find()
            .filter(Column::Pid.eq(pid))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// # Errors
    /// `EntityNotFound` if no upload is stored at `path`.
    pub async fn find_by_path(db: &DatabaseConnection, path: &str) -> ModelResult<Self> {
        uploads::Entity::find()
            .filter(Column::Path.eq(path))
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }

    /// # Errors
    /// On a database error.
    pub async fn recent(db: &DatabaseConnection) -> ModelResult<Vec<Self>> {
        Ok(uploads::Entity::find()
            .order_by_desc(Column::CreatedAt)
            .all(db)
            .await?)
    }

    /// Saves an image to storage under `media/<pid>.<ext>` and records it.
    ///
    /// # Errors
    /// 400 for an empty, oversized or non-image file; otherwise storage or database errors.
    pub async fn store(
        ctx: &AppContext,
        filename: &str,
        bytes: &Bytes,
        alt: Option<String>,
    ) -> ModelResult<Self> {
        if bytes.is_empty() {
            return Err(field_error("file", "empty", "The file is empty."));
        }
        if bytes.len() > MAX_BYTES {
            return Err(field_error(
                "file",
                "too_large",
                "Images must be 10 MB or smaller.",
            ));
        }
        let Some((mime, ext)) = sniff_image(bytes) else {
            return Err(field_error(
                "file",
                "unsupported",
                "Only PNG, JPEG, GIF, WebP and AVIF images are allowed.",
            ));
        };

        let pid = Uuid::new_v4();
        let path = format!("media/{pid}.{ext}");
        ctx.storage
            .upload(Path::new(&path), bytes)
            .await
            .map_err(ModelError::wrap)?;

        let size = i64::try_from(bytes.len()).map_err(ModelError::wrap)?;
        let inserted = ActiveModel {
            pid: Set(pid),
            filename: Set(filename.chars().take(255).collect()),
            path: Set(path.clone()),
            mime: Set(mime.to_string()),
            size: Set(size),
            alt: Set(alt.map(|a| a.trim().to_string()).filter(|a| !a.is_empty())),
            ..Default::default()
        }
        .insert(&ctx.db)
        .await;

        match inserted {
            Ok(upload) => Ok(upload),
            Err(err) => {
                // Don't leave an orphaned file behind
                let _ = ctx.storage.delete(Path::new(&path)).await;
                Err(err.into())
            }
        }
    }

    /// Reads the file's bytes from storage.
    ///
    /// # Errors
    /// When the file is missing from storage.
    pub async fn read(&self, ctx: &AppContext) -> ModelResult<Bytes> {
        let bytes: Vec<u8> = ctx
            .storage
            .download(Path::new(&self.path))
            .await
            .map_err(ModelError::wrap)?;
        Ok(Bytes::from(bytes))
    }

    /// Deletes the record, then the file. Posts using it as a cover lose the
    /// cover (FK is ON DELETE SET NULL); Markdown links to it will break.
    ///
    /// # Errors
    /// On a database error. A file already missing from storage is ignored.
    pub async fn destroy(self, ctx: &AppContext) -> ModelResult<()> {
        let path = self.path.clone();
        self.into_active_model().delete(&ctx.db).await?;
        let _ = ctx.storage.delete(Path::new(&path)).await;
        Ok(())
    }
}
