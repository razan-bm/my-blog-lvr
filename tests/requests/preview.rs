use loco_rs::testing::prelude::*;
use my_blog::app::App;
use serde_json::{json, Value};
use serial_test::serial;

use super::prepare_data;

#[tokio::test]
#[serial]
async fn preview_needs_the_token_and_shows_drafts() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let (k, v) = prepare_data::auth_header(&t);
        let res = request
            .post("/api/admin/posts")
            .add_header(k, v)
            .json(&json!({"title": "Secret draft", "body_md": "not yet"}))
            .await;
        let pid = serde_json::from_str::<Value>(&res.text()).unwrap()["pid"]
            .as_str()
            .unwrap()
            .to_string();

        assert_eq!(request.get("/api/preview/posts").await.status_code(), 401);
        let wrong = request
            .get("/api/preview/posts")
            .add_header("x-preview-token", "nope")
            .await;
        assert_eq!(wrong.status_code(), 401);

        let list = request
            .get("/api/preview/posts")
            .add_header("x-preview-token", "test-preview-token")
            .await;
        assert_eq!(list.status_code(), 200);
        let list: Value = serde_json::from_str(&list.text()).unwrap();
        assert_eq!(list[0]["status"], "draft");

        let show = request
            .get(&format!("/api/preview/posts/{pid}"))
            .add_header("x-preview-token", "test-preview-token")
            .await;
        assert_eq!(show.status_code(), 200);
        let show: Value = serde_json::from_str(&show.text()).unwrap();
        assert_eq!(show["body_md"], "not yet");

        // The public API still hides it
        let public = request.get("/api/public/posts/secret-draft").await;
        assert_eq!(public.status_code(), 404);
    })
    .await;
}
