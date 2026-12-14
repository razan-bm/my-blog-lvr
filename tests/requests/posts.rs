use loco_rs::{testing::prelude::*, TestServer};
use my_blog::app::App;
use serde_json::{json, Value};
use serial_test::serial;

use super::prepare_data;

async fn send(
    request: &TestServer,
    token: &str,
    method: &str,
    path: &str,
    body: Option<Value>,
) -> (u16, Value) {
    let (key, value) = prepare_data::auth_header(token);
    let req = match method {
        "POST" => request.post(path),
        "PUT" => request.put(path),
        "DELETE" => request.delete(path),
        _ => request.get(path),
    }
    .add_header(key, value);
    let res = match body {
        Some(body) => req.json(&body).await,
        None => req.await,
    };
    let status = res.status_code().as_u16();
    let json = serde_json::from_str(&res.text()).unwrap_or(Value::Null);
    (status, json)
}

async fn public(request: &TestServer, path: &str) -> (u16, Value) {
    let res = request.get(path).await;
    let json = serde_json::from_str(&res.text()).unwrap_or(Value::Null);
    (res.status_code().as_u16(), json)
}

#[tokio::test]
#[serial]
async fn admin_routes_require_auth() {
    request::<App, _, _>(|request, _ctx| async move {
        assert_eq!(request.get("/api/admin/posts").await.status_code(), 401);
        let res = request
            .post("/api/admin/posts")
            .json(&json!({"title": "x", "body_md": "x"}))
            .await;
        assert_eq!(res.status_code(), 401);
        assert_eq!(request.get("/api/admin/tags").await.status_code(), 401);
    })
    .await;
}

#[tokio::test]
#[serial]
async fn creates_drafts_with_unique_slugs_and_deduped_tags() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let body = json!({"title": "Hello Rust World", "body_md": "# Hi", "tags": ["Rust", "rust ", "Loco"]});

        let (status, post) = send(&request, &t, "POST", "/api/admin/posts", Some(body.clone())).await;
        assert_eq!(status, 201);
        assert_eq!(post["slug"], "hello-rust-world");
        assert_eq!(post["status"], "draft");
        assert!(post["published_at"].is_null());
        assert_eq!(post["tags"], json!([{"name": "Loco", "slug": "loco"}, {"name": "Rust", "slug": "rust"}]));

        let (_, second) = send(&request, &t, "POST", "/api/admin/posts", Some(body)).await;
        assert_eq!(second["slug"], "hello-rust-world-2", "same title gets a suffix");

        let dup = json!({"title": "x", "slug": "hello-rust-world", "body_md": "x"});
        let (status, _) = send(&request, &t, "POST", "/api/admin/posts", Some(dup)).await;
        assert_eq!(status, 409, "an explicit duplicate slug is a conflict");

        let bad = json!({"title": "x", "slug": "Bad Slug!", "body_md": "x"});
        let (status, err) = send(&request, &t, "POST", "/api/admin/posts", Some(bad)).await;
        assert_eq!(status, 400);
        assert!(err["errors"]["slug"].is_array());

        let blank = json!({"title": "   ", "body_md": "x"});
        let (status, err) = send(&request, &t, "POST", "/api/admin/posts", Some(blank)).await;
        assert_eq!(status, 400);
        assert!(err["errors"]["title"].is_array());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn only_published_posts_reach_the_public_api() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let body =
            json!({"title": "Live Post", "body_md": "body", "excerpt": "  ", "tags": ["Rust"]});
        let (_, post) = send(&request, &t, "POST", "/api/admin/posts", Some(body)).await;
        let pid = post["pid"].as_str().unwrap().to_string();
        assert!(
            post["excerpt"].is_null(),
            "a blank excerpt is stored as null"
        );

        let (_, list) = public(&request, "/api/public/posts").await;
        assert_eq!(list["total_items"], 0);
        assert_eq!(public(&request, "/api/public/posts/live-post").await.0, 404);
        assert_eq!(public(&request, "/api/public/tags").await.1, json!([]));

        let (status, published) = send(
            &request,
            &t,
            "POST",
            &format!("/api/admin/posts/{pid}/publish"),
            None,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(published["status"], "published");
        let first_published_at = published["published_at"].clone();
        assert!(!first_published_at.is_null());

        let (_, list) = public(&request, "/api/public/posts").await;
        assert_eq!(list["total_items"], 1);
        assert!(
            list["items"][0].get("body_md").is_none(),
            "lists carry no body"
        );
        let (status, show) = public(&request, "/api/public/posts/live-post").await;
        assert_eq!(status, 200);
        assert_eq!(show["body_md"], "body");
        assert_eq!(
            public(&request, "/api/public/posts?tag=rust").await.1["total_items"],
            1
        );
        assert_eq!(
            public(&request, "/api/public/posts?tag=nope").await.1["total_items"],
            0
        );
        assert_eq!(
            public(&request, "/api/public/tags").await.1,
            json!([{"name": "Rust", "slug": "rust", "post_count": 1}])
        );

        send(
            &request,
            &t,
            "POST",
            &format!("/api/admin/posts/{pid}/unpublish"),
            None,
        )
        .await;
        assert_eq!(
            public(&request, "/api/public/posts").await.1["total_items"],
            0
        );

        let (_, again) = send(
            &request,
            &t,
            "POST",
            &format!("/api/admin/posts/{pid}/publish"),
            None,
        )
        .await;
        assert_eq!(
            again["published_at"], first_published_at,
            "republishing keeps the original date"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn slug_can_change_until_first_publish() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        let (_, post) = send(
            &request,
            &t,
            "POST",
            "/api/admin/posts",
            Some(json!({"title": "Draft", "body_md": "x"})),
        )
        .await;
        let path = format!("/api/admin/posts/{}", post["pid"].as_str().unwrap());

        let edit = json!({"title": "Draft", "slug": "renamed", "body_md": "x"});
        let (status, renamed) = send(&request, &t, "PUT", &path, Some(edit)).await;
        assert_eq!(status, 200);
        assert_eq!(renamed["slug"], "renamed");

        send(&request, &t, "POST", &format!("{path}/publish"), None).await;
        let edit = json!({"title": "Draft", "slug": "other", "body_md": "x"});
        let (status, err) = send(&request, &t, "PUT", &path, Some(edit)).await;
        assert_eq!(status, 400);
        assert_eq!(err["errors"]["slug"][0]["code"], "locked");

        let edit = json!({"title": "New title", "body_md": "y", "tags": ["Web"]});
        let (status, kept) = send(&request, &t, "PUT", &path, Some(edit)).await;
        assert_eq!(status, 200);
        assert_eq!(kept["slug"], "renamed", "omitting the slug keeps it");
        assert_eq!(kept["title"], "New title");
        assert_eq!(kept["tags"], json!([{"name": "Web", "slug": "web"}]));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn admin_list_filters_and_delete() {
    request::<App, _, _>(|request, ctx| async move {
        let t = prepare_data::init_user_login(&request, &ctx).await.token;
        for title in ["Rust tips", "Cooking 100%", "rusty nails"] {
            send(
                &request,
                &t,
                "POST",
                "/api/admin/posts",
                Some(json!({"title": title, "body_md": "x"})),
            )
            .await;
        }
        let (_, all) = send(&request, &t, "GET", "/api/admin/posts", None).await;
        assert_eq!(all["total_items"], 3);
        assert_eq!(
            send(&request, &t, "GET", "/api/admin/posts?q=RUST", None)
                .await
                .1["total_items"],
            2
        );
        assert_eq!(
            send(&request, &t, "GET", "/api/admin/posts?q=%25", None)
                .await
                .1["total_items"],
            1,
            "% is literal"
        );
        assert_eq!(
            send(
                &request,
                &t,
                "GET",
                "/api/admin/posts?status=published",
                None
            )
            .await
            .1["total_items"],
            0
        );

        let pid = all["items"][0]["pid"].as_str().unwrap().to_string();
        let (status, _) = send(
            &request,
            &t,
            "DELETE",
            &format!("/api/admin/posts/{pid}"),
            None,
        )
        .await;
        assert_eq!(status, 204);
        assert_eq!(
            send(
                &request,
                &t,
                "GET",
                &format!("/api/admin/posts/{pid}"),
                None
            )
            .await
            .0,
            404
        );
    })
    .await;
}
