//! The htmx dashboard at /admin: write, edit and publish posts, manage images.
//! Signed-in only (cookie session); pages are Tera templates in assets/views/dashboard/.
#![allow(clippy::unused_async)]
use std::collections::BTreeMap;

use axum::{body::Bytes, http::HeaderMap};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    data::settings::Settings,
    dtos::uploads::UploadDto,
    models::{
        posts::{self, PostParams},
        uploads, users,
    },
};

const FLASH: &str = "flash";

type FieldErrors = BTreeMap<String, String>;

/// Takes the one-shot flash message out of the session.
fn take_flash(session: Session) -> (Session, Option<String>) {
    let flash = session.get::<String>(FLASH);
    let session = if flash.is_some() {
        session.remove(FLASH)
    } else {
        session
    };
    (session, flash)
}

fn redirect_with_flash(session: Session, to: &str, message: &str) -> Result<Response> {
    Ok((
        session.insert(FLASH, &message.to_string())?,
        format::redirect(to)?,
    )
        .into_response())
}

/// Turns a model error into per-field messages for the form, if it is the user's fault.
fn form_errors(err: &ModelError) -> Option<FieldErrors> {
    match err {
        ModelError::Validation(v) => Some(
            v.errors
                .iter()
                .map(|(field, list)| {
                    let message = list
                        .first()
                        .and_then(|e| e.message.clone())
                        .unwrap_or_else(|| "Invalid value.".to_string());
                    (field.clone(), message)
                })
                .collect(),
        ),
        ModelError::EntityAlreadyExists => Some(FieldErrors::from([(
            "slug".to_string(),
            "Another post already uses this slug.".to_string(),
        )])),
        _ => None,
    }
}

/// The editor form as submitted: every field is a string.
#[derive(Debug, Default, Deserialize, Serialize)]
struct PostForm {
    #[serde(default)]
    title: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    excerpt: String,
    #[serde(default)]
    body_md: String,
    /// Comma-separated.
    #[serde(default)]
    tags: String,
    /// Upload pid, or empty for no cover.
    #[serde(default)]
    cover: String,
}

impl PostForm {
    fn from_post(
        post: &posts::Model,
        tags: &[crate::models::tags::Model],
        cover: Option<&uploads::Model>,
    ) -> Self {
        Self {
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone().unwrap_or_default(),
            body_md: post.body_md.clone(),
            tags: tags
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            cover: cover.map(|c| c.pid.to_string()).unwrap_or_default(),
        }
    }

    fn to_params(&self) -> std::result::Result<PostParams, FieldErrors> {
        let cover = match self.cover.trim() {
            "" => None,
            pid => Some(Uuid::parse_str(pid).map_err(|_| {
                FieldErrors::from([(
                    "cover".to_string(),
                    "Pick an image from the list.".to_string(),
                )])
            })?),
        };
        Ok(PostParams {
            title: self.title.clone(),
            slug: Some(self.slug.trim().to_string()).filter(|s| !s.is_empty()),
            excerpt: Some(self.excerpt.clone()),
            body_md: self.body_md.clone(),
            cover,
            tags: self
                .tags
                .split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect(),
        })
    }
}

/// What the editor shows about an existing post besides the form fields.
#[derive(Debug, Serialize)]
struct PostMeta {
    pid: Uuid,
    status: String,
    published_at: Option<String>,
    updated_at: String,
    slug_locked: bool,
}

impl From<&posts::Model> for PostMeta {
    fn from(p: &posts::Model) -> Self {
        Self {
            pid: p.pid,
            status: p.status.clone(),
            published_at: p
                .published_at
                .map(|d| d.format("%Y-%m-%d %H:%M").to_string()),
            updated_at: p.updated_at.format("%Y-%m-%d %H:%M").to_string(),
            slug_locked: p.published_at.is_some(),
        }
    }
}

#[derive(Debug, Serialize)]
struct PostRow {
    pid: Uuid,
    title: String,
    slug: String,
    status: String,
    tags: Vec<String>,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    status: Option<String>,
    q: Option<String>,
}

#[allow(clippy::too_many_arguments)]
async fn render_editor(
    v: &TeraView,
    ctx: &AppContext,
    user: &users::Model,
    session: Session,
    form: &PostForm,
    errors: &FieldErrors,
    post: Option<&posts::Model>,
    status: axum::http::StatusCode,
) -> Result<Response> {
    let (session, flash) = take_flash(session);
    let images: Vec<UploadDto> = uploads::Model::recent(&ctx.db)
        .await?
        .iter()
        .map(UploadDto::from)
        .collect();
    let preview_url = match post {
        Some(p) => Settings::from_context(ctx)?.preview_url(&p.pid),
        None => None,
    };
    let page = format::render().status(status).view(
        v,
        "dashboard/posts/form.html",
        data!({
            "nav": "posts",
            "user": user.name,
            "flash": flash,
            "form": form,
            "errors": errors,
            "post": post.map(PostMeta::from),
            "images": images,
            "preview_url": preview_url,
        }),
    )?;
    Ok((session, page).into_response())
}

#[debug_handler]
async fn home(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(_ctx): State<AppContext>,
) -> Result<Response> {
    format::redirect("/admin/posts")
}

#[debug_handler]
async fn list(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    headers: HeaderMap,
    Query(filters): Query<ListQuery>,
    Query(pagination): Query<query::PaginationQuery>,
) -> Result<Response> {
    let status = filters
        .status
        .as_deref()
        .filter(|s| matches!(*s, "draft" | "published"));
    let search = filters.q.as_deref().unwrap_or_default();
    let res = posts::Model::admin_page(&ctx.db, status, Some(search), &pagination).await?;
    let related = posts::Model::load_related(&ctx.db, &res.page).await?;
    let rows: Vec<PostRow> = res
        .page
        .iter()
        .map(|p| PostRow {
            pid: p.pid,
            title: p.title.clone(),
            slug: p.slug.clone(),
            status: p.status.clone(),
            tags: related.tags_for(p).iter().map(|t| t.name.clone()).collect(),
            updated_at: p.updated_at.format("%Y-%m-%d %H:%M").to_string(),
        })
        .collect();
    let data = data!({
        "nav": "posts",
        "user": user.name,
        "rows": rows,
        "status": status.unwrap_or(""),
        "q": search,
        // Tera here has no `urlencode` filter, so links get it pre-encoded
        "q_enc": loco_rs::auth::session::encode(search),
        "page": res.meta.page,
        "total_pages": res.meta.total_pages,
        "total_items": res.meta.total_items,
    });

    // htmx live search swaps just the table body
    let wants_rows = headers
        .get("hx-target")
        .is_some_and(|t| t.as_bytes() == b"post-rows");
    if wants_rows {
        return format::render().view(&v, "dashboard/posts/_rows.html", data);
    }
    let (session, flash) = take_flash(session);
    let mut data = data;
    data["flash"] = serde_json::json!(flash);
    Ok((
        session,
        format::render().view(&v, "dashboard/posts/index.html", data)?,
    )
        .into_response())
}

#[debug_handler]
async fn new(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
) -> Result<Response> {
    let form = PostForm::default();
    render_editor(
        &v,
        &ctx,
        &user,
        session,
        &form,
        &FieldErrors::new(),
        None,
        axum::http::StatusCode::OK,
    )
    .await
}

#[debug_handler]
async fn create(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    Form(form): Form<PostForm>,
) -> Result<Response> {
    let unprocessable = axum::http::StatusCode::UNPROCESSABLE_ENTITY;
    let params = match form.to_params() {
        Ok(params) => params,
        Err(errors) => {
            return render_editor(
                &v,
                &ctx,
                &user,
                session,
                &form,
                &errors,
                None,
                unprocessable,
            )
            .await
        }
    };
    match posts::Model::create_draft(&ctx.db, user.id, &params).await {
        Ok(post) => redirect_with_flash(
            session,
            &format!("/admin/posts/{}/edit", post.pid),
            "Draft created.",
        ),
        Err(err) => match form_errors(&err) {
            Some(errors) => {
                render_editor(
                    &v,
                    &ctx,
                    &user,
                    session,
                    &form,
                    &errors,
                    None,
                    unprocessable,
                )
                .await
            }
            None => Err(err.into()),
        },
    }
}

#[debug_handler]
async fn edit(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid).await?;
    let tags = post.tags(&ctx.db).await?;
    let cover = post.cover(&ctx.db).await?;
    let form = PostForm::from_post(&post, &tags, cover.as_ref());
    render_editor(
        &v,
        &ctx,
        &user,
        session,
        &form,
        &FieldErrors::new(),
        Some(&post),
        axum::http::StatusCode::OK,
    )
    .await
}

#[debug_handler]
async fn update(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
    Form(form): Form<PostForm>,
) -> Result<Response> {
    let unprocessable = axum::http::StatusCode::UNPROCESSABLE_ENTITY;
    let post = posts::Model::find_by_pid(&ctx.db, pid).await?;
    let params = match form.to_params() {
        Ok(params) => params,
        Err(errors) => {
            return render_editor(
                &v,
                &ctx,
                &user,
                session,
                &form,
                &errors,
                Some(&post),
                unprocessable,
            )
            .await
        }
    };
    match post
        .clone()
        .into_active_model()
        .apply(&ctx.db, &params)
        .await
    {
        Ok(saved) => redirect_with_flash(
            session,
            &format!("/admin/posts/{}/edit", saved.pid),
            "Saved.",
        ),
        Err(err) => match form_errors(&err) {
            Some(errors) => {
                render_editor(
                    &v,
                    &ctx,
                    &user,
                    session,
                    &form,
                    &errors,
                    Some(&post),
                    unprocessable,
                )
                .await
            }
            None => Err(err.into()),
        },
    }
}

#[debug_handler]
async fn publish(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .publish(&ctx.db)
        .await?;
    redirect_with_flash(
        session,
        &format!("/admin/posts/{}/edit", post.pid),
        "Published. It goes live on the next site build.",
    )
}

#[debug_handler]
async fn unpublish(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    let post = posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .unpublish(&ctx.db)
        .await?;
    redirect_with_flash(
        session,
        &format!("/admin/posts/{}/edit", post.pid),
        "Moved back to draft. It disappears on the next site build.",
    )
}

#[debug_handler]
async fn destroy(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    posts::Model::find_by_pid(&ctx.db, pid)
        .await?
        .into_active_model()
        .delete(&ctx.db)
        .await?;
    redirect_with_flash(session, "/admin/posts", "Post deleted.")
}

#[debug_handler]
async fn media(
    CurrentUser(user): CurrentUser<users::Model>,
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
) -> Result<Response> {
    let images: Vec<UploadDto> = uploads::Model::recent(&ctx.db)
        .await?
        .iter()
        .map(UploadDto::from)
        .collect();
    let (session, flash) = take_flash(session);
    let page = format::render().view(
        &v,
        "dashboard/uploads/index.html",
        data!({ "nav": "media", "user": user.name, "flash": flash, "images": images }),
    )?;
    Ok((session, page).into_response())
}

/// Multipart `file` + optional `alt`. The editor posts with `Accept: application/json`
/// and gets the upload back; the media page posts a plain form and is redirected.
#[debug_handler]
async fn upload(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response> {
    let wants_json = headers
        .get(axum::http::header::ACCEPT)
        .and_then(|a| a.to_str().ok())
        .is_some_and(|a| a.contains("application/json"));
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
                if !bytes.is_empty() {
                    file = Some((name, bytes));
                }
            }
            Some("alt") => {
                alt = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| Error::BadRequest(e.to_string()))?,
                )
            }
            _ => {}
        }
    }

    let result = match file {
        Some((name, bytes)) => uploads::Model::store(&ctx, &name, &bytes, alt).await,
        None => Err(crate::models::field_error(
            "file",
            "missing",
            "Choose an image first.",
        )),
    };
    match (result, wants_json) {
        (Ok(upload), true) => format::json(UploadDto::from(&upload)),
        (Ok(_), false) => redirect_with_flash(session, "/admin/uploads", "Image uploaded."),
        (Err(err), json) => match form_errors(&err) {
            Some(errors) => {
                let message = errors.into_values().next().unwrap_or_default();
                if json {
                    format::render()
                        .status(axum::http::StatusCode::UNPROCESSABLE_ENTITY)
                        .json(serde_json::json!({ "error": message }))
                } else {
                    redirect_with_flash(session, "/admin/uploads", &message)
                }
            }
            None => Err(err.into()),
        },
    }
}

#[debug_handler]
async fn delete_upload(
    CurrentUser(_user): CurrentUser<users::Model>,
    State(ctx): State<AppContext>,
    session: Session,
    Path(pid): Path<Uuid>,
) -> Result<Response> {
    uploads::Model::find_by_pid(&ctx.db, pid)
        .await?
        .destroy(&ctx)
        .await?;
    redirect_with_flash(
        session,
        "/admin/uploads",
        "Image deleted. Posts that used it as a cover now have none.",
    )
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/admin")
        .add("/", get(home))
        .add("/posts", get(list))
        .add("/posts", post(create))
        .add("/posts/new", get(new))
        .add("/posts/{pid}", post(update))
        .add("/posts/{pid}/edit", get(edit))
        .add("/posts/{pid}/publish", post(publish))
        .add("/posts/{pid}/unpublish", post(unpublish))
        .add("/posts/{pid}/delete", post(destroy))
        .add("/uploads", get(media))
        .add("/uploads", post(upload))
        .add("/uploads/{pid}/delete", post(delete_upload))
}
