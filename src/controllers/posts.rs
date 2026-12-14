//! Dashboard API: every post, drafts included. JWT required.
#![allow(clippy::unused_async)]
use axum::http::StatusCode;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    dtos::{common::Page, posts::PostDto, tags::TagDto},
    models::{
        posts::{self, PostParams},
        tags, users,
    },
};

#[derive(Debug, Deserialize)]
struct ListFilters {
    status: Option<String>,
    q: Option<String>,
}

/// Renders one post with its tags and cover.
async fn post_dto(ctx: &AppContext, post: &posts::Model) -> Result<PostDto> {
    let tags = post.tags(&ctx.db).await?;
    let cover = post.cover(&ctx.db).await?;
    Ok(PostDto::new(post, &tags, cover.as_ref()))
}

#[debug_handler]
async fn list(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Query(filters): Query<ListFilters>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Response> {
    let res = posts::Model::admin_page(
        &ctx.db,
        filters.status.as_deref(),
        filters.q.as_deref(),
        &pagination,
    )
    .await?;
    let related = posts::Model::load_related(&ctx.db, &res.page).await?;
    let items = res
        .page
        .iter()
        .map(|p| PostDto::new(p, related.tags_for(p), related.cover_for(p)))
        .collect();
    format::json(Page {
        items,
        page: res.meta.page,
        page_size: res.meta.page_size,
        total_pages: res.meta.total_pages,
        total_items: res.meta.total_items,
    })
}

#[debug_handler]
async fn get_one(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid).await?;
    format::json(post_dto(&ctx, &post).await?)
}

#[debug_handler]
async fn create(
    auth: auth::JWTWithUser<users::Model>,
    State(ctx): State<AppContext>,
    Json(params): Json<PostParams>,
) -> Result<Response> {
    let post = posts::Model::create_draft(&ctx.db, auth.user.id, &params).await?;
    format::render()
        .status(StatusCode::CREATED)
        .json(post_dto(&ctx, &post).await?)
}

#[debug_handler]
async fn update(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
    Json(params): Json<PostParams>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .apply(&ctx.db, &params)
        .await?;
    format::json(post_dto(&ctx, &post).await?)
}

#[debug_handler]
async fn publish(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .publish(&ctx.db)
        .await?;
    format::json(post_dto(&ctx, &post).await?)
}

#[debug_handler]
async fn unpublish(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .unpublish(&ctx.db)
        .await?;
    format::json(post_dto(&ctx, &post).await?)
}

#[debug_handler]
async fn remove(
    _auth: auth::JWT,
    State(ctx): State<AppContext>,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .delete(&ctx.db)
        .await?;
    format::render().status(StatusCode::NO_CONTENT).empty()
}

#[debug_handler]
async fn list_tags(_auth: auth::JWT, State(ctx): State<AppContext>) -> Result<Response> {
    let tags = tags::Model::all_sorted(&ctx.db).await?;
    format::json(tags.iter().map(TagDto::from).collect::<Vec<_>>())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/admin")
        .add("/posts", get(list))
        .add("/posts", post(create))
        .add("/posts/{pid}", get(get_one))
        .add("/posts/{pid}", put(update))
        .add("/posts/{pid}", delete(remove))
        .add("/posts/{pid}/publish", post(publish))
        .add("/posts/{pid}/unpublish", post(unpublish))
        .add("/tags", get(list_tags))
}
