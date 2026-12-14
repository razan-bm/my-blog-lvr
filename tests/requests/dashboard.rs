use loco_rs::{app::AppContext, testing::prelude::*};
use my_blog::{
    app::App,
    models::users::{self, RegisterParams},
};
use serial_test::serial;

async fn create_user(ctx: &AppContext) -> users::Model {
    let params = RegisterParams {
        email: "me@example.com".to_string(),
        password: "correct-horse".to_string(),
        name: "Me".to_string(),
    };
    users::Model::create_with_password(&ctx.db, &params)
        .await
        .unwrap()
}

#[tokio::test]
#[serial]
async fn signed_out_visitors_are_sent_to_login() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request
            .get("/admin/posts")
            .add_header("accept", "text/html")
            .await;
        assert!(res.status_code().is_redirection());
        let to = res.header("location").to_str().unwrap().to_string();
        assert!(to.starts_with("/admin/login"), "redirected to {to}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn write_and_publish_a_post_through_the_dashboard() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = create_user(&ctx).await;
        sign_in(&mut request, &ctx, user.pid.to_string())
            .await
            .unwrap();
        // Keep session cookies from responses (flash messages), like a browser
        request.save_cookies();

        let res = request.get("/admin/posts").await;
        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains("No posts yet."));

        // Validation errors re-render the form with the typed values kept
        let res = request
            .post("/admin/posts")
            .form(&[
                ("title", ""),
                ("slug", "Bad Slug"),
                ("body_md", "x"),
                ("tags", ""),
                ("cover", ""),
            ])
            .await;
        assert_eq!(res.status_code(), 422);
        let page = res.text();
        assert!(page.contains("Title must be 1-200 characters."));
        assert!(page.contains("value=\"Bad Slug\""));

        let res = request
            .post("/admin/posts")
            .form(&[
                ("title", "From the dashboard"),
                ("slug", ""),
                ("excerpt", ""),
                ("body_md", "## Hi"),
                ("tags", "Rust, htmx"),
                ("cover", ""),
            ])
            .await;
        assert!(res.status_code().is_redirection());
        let edit = res.header("location").to_str().unwrap().to_string();
        assert!(edit.ends_with("/edit"));

        let page = request.get(&edit).await.text();
        assert!(
            page.contains("Draft created."),
            "flash shows after redirect"
        );
        assert!(page.contains("value=\"from-the-dashboard\""));
        assert!(page.contains("Rust, htmx") || page.contains("htmx, Rust"));
        let pid = edit
            .trim_start_matches("/admin/posts/")
            .trim_end_matches("/edit");
        assert!(page.contains(&format!("href=\"http://localhost:4321/preview/{pid}/\"")));
        assert!(
            !request.get(&edit).await.text().contains("Draft created."),
            "flash shows once"
        );

        let publish = edit.replace("/edit", "/publish");
        assert!(request.post(&publish).await.status_code().is_redirection());
        let page = request.get(&edit).await.text();
        assert!(page.contains("Locked: this post has been published"));

        let public = request.get("/api/public/posts/from-the-dashboard").await;
        assert_eq!(public.status_code(), 200);

        // htmx live search returns only the rows
        let rows = request
            .get("/admin/posts?q=dashboard")
            .add_header("hx-request", "true")
            .add_header("hx-target", "post-rows")
            .await
            .text();
        assert!(rows.contains("From the dashboard"));
        assert!(!rows.contains("<html"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn cross_site_form_posts_are_refused() {
    request::<App, _, _>(|mut request, ctx| async move {
        let user = create_user(&ctx).await;
        sign_in(&mut request, &ctx, user.pid.to_string())
            .await
            .unwrap();
        let res = request
            .post("/admin/posts")
            .add_header("sec-fetch-site", "cross-site")
            .form(&[("title", "x"), ("body_md", "x")])
            .await;
        assert_eq!(res.status_code(), 403);
    })
    .await;
}
