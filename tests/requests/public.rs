use loco_rs::testing::prelude::*;
use my_blog::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn public_api_needs_no_auth_and_starts_empty() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/api/public/posts").await;
        assert_eq!(res.status_code(), 200);
        let body: serde_json::Value = serde_json::from_str(&res.text()).unwrap();
        assert_eq!(body["total_items"], 0);
        assert_eq!(request.get("/api/public/tags").await.status_code(), 200);
        assert_eq!(
            request.get("/api/public/posts/missing").await.status_code(),
            404
        );
    })
    .await;
}
