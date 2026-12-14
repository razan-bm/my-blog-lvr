use loco_rs::testing::prelude::*;
use my_blog::app::App;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn unknown_or_escaping_media_paths_are_404() {
    request::<App, _, _>(|request, _ctx| async move {
        assert_eq!(request.get("/media/nope.png").await.status_code(), 404);
        assert_eq!(
            request
                .get("/media/..%2F..%2Fconfig%2Fdevelopment.yaml")
                .await
                .status_code(),
            404
        );
    })
    .await;
}
