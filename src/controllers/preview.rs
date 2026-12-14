//! Draft preview for the Astro dev server: any post, drafts included.
//! Needs `settings.preview_token` (dev only) sent as `x-preview-token`.
#![allow(clippy::unused_async)]
use axum::http::HeaderMap;
use loco_rs::prelude::*;
use serde::Serialize;

use crate::{data::settings::Settings, dtos::posts::PostDetailDto, models::posts};

#[derive(Debug, Serialize)]
struct PreviewItem {
    pid: Uuid,
    slug: String,
    title: String,
    status: String,
}

/// 404 when preview is off (so the route looks absent), 401 for a missing or wrong token.
fn check_token(ctx: &AppContext, headers: &HeaderMap) -> Result<()> {
    let settings = Settings::from_context(ctx)?;
    let Some(expected) = settings.preview_token() else {
        return Err(Error::NotFound);
    };
    let given = headers
        .get("x-preview-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if given == expected {
        Ok(())
    } else {
        Err(Error::Unauthorized("bad preview token".to_string()))
    }
}

#[debug_handler]
async fn list(State(ctx): State<AppContext>, headers: HeaderMap) -> Result<Response> {
    check_token(&ctx, &headers)?;
    let posts = posts::Model::all_for_preview(&ctx.db).await?;
    format::json(
        posts
            .iter()
            .map(|p| PreviewItem {
                pid: p.pid,
                slug: p.slug.clone(),
                title: p.title.clone(),
                status: p.status.clone(),
            })
            .collect::<Vec<_>>(),
    )
}

#[debug_handler]
async fn show(
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    check_token(&ctx, &headers)?;
    let post = posts::Model::find_by_pid(&ctx.db, pid).await?;
    let tags = post.tags(&ctx.db).await?;
    let cover = post.cover(&ctx.db).await?;
    format::json(PostDetailDto::new(&post, &tags, cover.as_ref()))
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/preview")
        .add("/posts", get(list))
        .add("/posts/{pid}", get(show))
}
