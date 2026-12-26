use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const FAILED: &str = "These credentials do not match our records.";

#[laravel::test]
async fn a_player_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Max",
        email: "max@example.com",
        password: "password",
    })
    .await?;

    let response = app
        .post("/login")
        .form([("email", "Max@Example.com"), ("password", "password")])
        .await;
    response.assert_redirect_to("/").assert_authenticated_as(&user);

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("auth", json!({ "user": { "name": "Max" } }));

    Ok(())
}

#[laravel::test]
async fn a_failed_login_does_not_reveal_whether_the_account_exists(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for email in [user.email.as_str(), "nobody@example.com"] {
        app.post("/login")
            .form([("email", email), ("password", "wrong password")])
            .await
            .assert_invalid_messages(&[("email", FAILED)])
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn login_attempts_are_throttled_whether_or_not_the_account_exists(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    app.freeze_time();

    for email in [user.email.as_str(), "nobody@example.com"] {
        for _ in 0..5 {
            app.post("/login")
                .form([("email", email), ("password", "wrong password")])
                .await
                .assert_invalid_messages(&[("email", FAILED)]);
        }

        app.post("/login")
            .form([("email", email), ("password", "password")])
            .await
            .assert_invalid_messages(&[("email", "Too many login attempts. Try again in 12 seconds.")])
            .assert_guest();
    }

    app.travel(1.minutes());

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn logging_in_resets_the_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    app.freeze_time();

    for _ in 0..2 {
        for _ in 0..4 {
            app.post("/login")
                .form([("email", user.email.as_str()), ("password", "wrong password")])
                .await
                .assert_invalid_messages(&[("email", FAILED)]);
        }

        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await
            .assert_authenticated_as(&user);
    }

    Ok(())
}

#[laravel::test]
async fn one_client_cannot_try_many_accounts(app: Application) {
    for attempt in 0..30 {
        app.post("/login")
            .form([
                ("email", format!("player{attempt}@example.com")),
                ("password", "password".to_owned()),
            ])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", "another@example.com"), ("password", "password")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn a_player_can_log_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/").assert_guest();

    app.get("/")
        .with_cookies_from(&logout)
        .await
        .assert_inertia()
        .equals("auth", json!({ "user": null }));

    Ok(())
}

#[laravel::test]
async fn a_guest_who_logs_out_is_sent_to_the_login_page(app: Application) {
    app.post("/logout").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_logged_in_player_skips_the_guest_pages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for page in ["/login", "/register"] {
        app.get(page).acting_as(&user).await.assert_redirect_to("/");
    }

    Ok(())
}

#[laravel::test]
async fn an_expired_form_sends_the_visitor_back_with_a_notice(app: Application) {
    let expired = app
        .post("/login")
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .header("referer", "/login")
        .await;
    expired.assert_status(303).assert_redirect_to("/login");

    app.get("/login")
        .with_cookies_from(&expired)
        .await
        .assert_inertia()
        .equals("status", "The page expired. Please try again.");
}
