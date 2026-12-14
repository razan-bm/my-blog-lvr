//! Dashboard sign-in and sign-out (cookie session, separate from the JSON API's JWT).
#![allow(clippy::unused_async)]
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::models::users;

#[derive(Debug, Deserialize)]
struct LoginForm {
    email: String,
    password: String,
    #[serde(default)]
    return_to: String,
}

#[derive(Debug, Deserialize)]
struct LoginQuery {
    return_to: Option<String>,
}

/// Only same-site dashboard paths, so `return_to` can't bounce the user elsewhere.
fn safe_return_to(path: &str) -> &str {
    if path.starts_with("/admin") && !path.starts_with("//") && !path.contains("://") {
        path
    } else {
        "/admin/posts"
    }
}

#[debug_handler]
async fn new(
    ViewEngine(v): ViewEngine<TeraView>,
    State(_ctx): State<AppContext>,
    Query(q): Query<LoginQuery>,
) -> Result<Response> {
    format::render().view(
        &v,
        "dashboard/login.html",
        data!({ "return_to": q.return_to.unwrap_or_default(), "email": "", "error": null }),
    )
}

#[debug_handler]
async fn create(
    ViewEngine(v): ViewEngine<TeraView>,
    State(ctx): State<AppContext>,
    session: Session,
    Form(form): Form<LoginForm>,
) -> Result<Response> {
    let Some(user) = users::Model::authenticate(&ctx.db, &form.email, &form.password).await? else {
        return format::render()
            .status(axum::http::StatusCode::UNPROCESSABLE_ENTITY)
            .view(
                &v,
                "dashboard/login.html",
                data!({
                    "return_to": form.return_to,
                    "email": form.email,
                    "error": "Wrong email or password.",
                }),
            );
    };
    // renew() starts a fresh session so an id planted before sign-in is useless
    let session = session.renew().set_user_id(user.pid.to_string());
    Ok((session, format::redirect(safe_return_to(&form.return_to))?).into_response())
}

#[debug_handler]
async fn destroy(State(_ctx): State<AppContext>, session: Session) -> Result<Response> {
    Ok((session.clear(), format::redirect("/admin/login")?).into_response())
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/admin")
        .add("/login", get(new))
        .add("/login", post(create))
        .add("/logout", post(destroy))
}
