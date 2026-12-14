//! Public read API used by the static site build: published posts only, no auth.
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    dtos::{
        common::Page,
        posts::{PostDetailDto, PostSummaryDto},
        tags::TagCountDto,
    },
    models::{posts, tags},
};

#[derive(Debug, Deserialize)]
struct PostFilters {
    /// A tag slug.
    tag: Option<String>,
}

#[debug_handler]
async fn list_posts(
    State(ctx): State<AppContext>,
    Query(filters): Query<PostFilters>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Response> {
    let res = posts::Model::published_page(&ctx.db, filters.tag.as_deref(), &pagination).await?;
    let related = posts::Model::load_related(&ctx.db, &res.page).await?;
    let items = res
        .page
        .iter()
        .map(|p| PostSummaryDto::new(p, related.tags_for(p), related.cover_for(p)))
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
async fn show_post(State(ctx): State<AppContext>, Path(slug): Path<String>) -> Result<Response> {
    let post = posts::Model::find_published_by_slug(&ctx.db, &slug).await?;
    let tags = post.tags(&ctx.db).await?;
    let cover = post.cover(&ctx.db).await?;
    format::json(PostDetailDto::new(&post, &tags, cover.as_ref()))
}

#[debug_handler]
async fn list_tags(State(ctx): State<AppContext>) -> Result<Response> {
    let tags = tags::Model::published_with_counts(&ctx.db).await?;
    format::json(tags.into_iter().map(TagCountDto::from).collect::<Vec<_>>())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/api/public")
        .add("/posts", get(list_posts))
        .add("/posts/{slug}", get(show_post))
        .add("/tags", get(list_tags))
}
