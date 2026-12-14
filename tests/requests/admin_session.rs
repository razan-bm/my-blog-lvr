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

fn location(res: &axum_test::TestResponse) -> String {
    res.header("location").to_str().unwrap().to_string()
}

#[tokio::test]
#[serial]
async fn login_page_renders() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/admin/login").await;
        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains("Sign in"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn wrong_password_is_rejected_without_saying_which_part() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx).await;
        for (email, password) in [
            ("me@example.com", "nope"),
            ("nobody@example.com", "correct-horse"),
        ] {
            let res = request
                .post("/admin/login")
                .form(&[("email", email), ("password", password), ("return_to", "")])
                .await;
            assert_eq!(res.status_code(), 422);
            assert!(res.text().contains("Wrong email or password."));
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_redirects_only_to_dashboard_paths() {
    request::<App, _, _>(|request, ctx| async move {
        create_user(&ctx).await;
        let login = |return_to: &'static str| {
            request.post("/admin/login").form(&[
                ("email", "me@example.com"),
                ("password", "correct-horse"),
                ("return_to", return_to),
            ])
        };
        let res = login("/admin/posts?status=draft").await;
        assert!(res.status_code().is_redirection());
        assert_eq!(location(&res), "/admin/posts?status=draft");

        for evil in ["//evil.example", "https://evil.example/admin", "/elsewhere"] {
            let res = login(evil).await;
            assert_eq!(
                location(&res),
                "/admin/posts",
                "{evil} must not be followed"
            );
        }
    })
    .await;
}
