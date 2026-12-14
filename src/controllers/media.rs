//! Serves uploaded files at /media/<file>, the same URLs the static site uses.
#![allow(clippy::unused_async)]
use axum::http::header;
use loco_rs::prelude::*;

use crate::models::uploads;

#[debug_handler]
async fn show(State(ctx): State<AppContext>, Path(file): Path<String>) -> Result<Response> {
    // Only paths recorded in the DB are served, so `file` can't escape the storage root
    let upload = uploads::Model::find_by_path(&ctx.db, &format!("media/{file}")).await?;
    let bytes = upload.read(&ctx).await?;
    Ok((
        [
            (header::CONTENT_TYPE, upload.mime),
            (
                header::CACHE_CONTROL,
                "public, max-age=31536000, immutable".to_string(),
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        bytes,
    )
        .into_response())
}

pub fn routes() -> Routes {
    Routes::new().prefix("/media").add("/{file}", get(show))
}
