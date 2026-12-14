//! Dashboard API for images. JWT required.
#![allow(clippy::unused_async)]
use axum::{body::Bytes, http::StatusCode};
use loco_rs::prelude::*;

use crate::{dtos::uploads::UploadDto, models::uploads};

/// Multipart form: `file` (the image) and optional `alt`.
#[debug_handler]
async fn create(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    mut multipart: Multipart,
) -> Result<Response> {
    let mut file: Option<(String, Bytes)> = None;
    let mut alt: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| Error::BadRequest(e.to_string()))?
    {
        match field.name() {
            Some("file") => {
                let name = field.file_name().unwrap_or("upload").to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| Error::BadRequest(e.to_string()))?;
                file = Some((name, bytes));
            }
            Some("alt") => {
                alt = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| Error::BadRequest(e.to_string()))?,
                );
            }
            _ => {}
        }
    }
    let Some((name, bytes)) = file else {
        return bad_request("missing `file` field");
    };
    let upload = uploads::Model::store(&ctx, &name, &bytes, alt).await?;
    format::render()
        .status(StatusCode::CREATED)
        .json(UploadDto::from(&upload))
}

#[debug_handler]
async fn list(_auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let uploads = uploads::Model::recent(&ctx.db).await?;
    format::json(uploads.iter().map(UploadDto::from).collect::<Vec<_>>())
}

#[debug_handler]
async fn remove(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    uploads::Model::find_by_pid(&ctx.db, pid)
        .await?
        .destroy(&ctx)
        .await?;
    format::render().status(StatusCode::NO_CONTENT).empty()
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/admin/uploads")
        .add("/", get(list))
        .add("/", post(create))
        .add("/{pid}", delete(remove))
}
