use axum_test::multipart::{MultipartForm, Part};
use loco_rs::testing::prelude::*;
use my_blog::app::App;
use serde_json::{json, Value};
use serial_test::serial;

use super::prepare_data;

/// Smallest valid PNG: 1x1, one pixel.
const PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0xC9, 0xFE, 0x92, 0xEF, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

fn form(bytes: &'static [u8], name: &str) -> MultipartForm {
    MultipartForm::new()
        .add_part("file", Part::bytes(bytes).file_name(name.to_string()))
        .add_text("alt", "a dot")
}

#[tokio::test]
#[serial]
async fn uploads_serve_and_clear_covers_on_delete() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let (k, v) = prepare_data::auth_header(&t);

        let res = request
            .post("/api/admin/uploads")
            .multipart(form(PNG, "dot.png"))
            .await;
        assert_eq!(res.status_code(), 401);

        let res = request
            .post("/api/admin/uploads")
            .add_header(k.clone(), v.clone())
            .multipart(form(PNG, "dot.png"))
            .await;
        assert_eq!(res.status_code(), 201);
        let upload: Value = serde_json::from_str(&res.text()).unwrap();
        assert_eq!(upload["mime"], "image/png");
        assert_eq!(upload["alt"], "a dot");
        let url = upload["url"].as_str().unwrap().to_string();
        let pid = upload["pid"].as_str().unwrap().to_string();

        let served = request.get(&url).await;
        assert_eq!(served.status_code(), 200);
        assert_eq!(served.header("content-type"), "image/png");
        assert_eq!(served.as_bytes().as_ref(), PNG);

        // Use it as a cover, then delete it: the cover must clear, the file must go
        let body = json!({"title": "With cover", "body_md": "x", "cover": pid});
        let res = request
            .post("/api/admin/posts")
            .add_header(k.clone(), v.clone())
            .json(&body)
            .await;
        let post: Value = serde_json::from_str(&res.text()).unwrap();
        assert_eq!(post["cover"]["url"], url);

        let res = request
            .delete(&format!("/api/admin/uploads/{pid}"))
            .add_header(k.clone(), v.clone())
            .await;
        assert_eq!(res.status_code(), 204);
        assert_eq!(request.get(&url).await.status_code(), 404);
        let res = request
            .get(&format!(
                "/api/admin/posts/{}",
                post["pid"].as_str().unwrap()
            ))
            .add_header(k, v)
            .await;
        let post: Value = serde_json::from_str(&res.text()).unwrap();
        assert!(post["cover"].is_null());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn rejects_files_that_are_not_images() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let (k, v) = prepare_data::auth_header(&t);
        let res = request
            .post("/api/admin/uploads")
            .add_header(k, v)
            .multipart(form(b"<svg onload=alert(1)>", "evil.png"))
            .await;
        assert_eq!(res.status_code(), 400);
        let err: Value = serde_json::from_str(&res.text()).unwrap();
        assert_eq!(err["errors"]["file"][0]["code"], "unsupported");
    })
    .await;
}
