use app::models::User;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

const FORM: [(&str, &str); 4] = [
    ("name", "Max"),
    ("email", "Max@Example.com"),
    ("password", "correct horse"),
    ("password_confirmation", "correct horse"),
];

fn closed() -> Application {
    app::testing::configure()
        .with_env("REGISTRATION_OPEN", "false")
        .create()
}

#[laravel::test]
async fn a_visitor_can_register_and_then_log_in(app: Application) -> laravel::Result<()> {
    app.get("/register")
        .await
        .assert_inertia()
        .component("auth/Register")
        .equals("registration_open", true);

    let response = app.post("/register").form(FORM).await;
    response.assert_redirect_to("/login").assert_guest();

    app.get("/login")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("auth/Login")
        .flash("registered_email", "max@example.com");

    let user = User::first_where(User::email.eq("max@example.com")).await?.unwrap();
    assert_eq!(user.name, "Max");

    app.post("/login")
        .form([("email", "max@example.com"), ("password", "correct horse")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn registering_a_known_email_looks_the_same_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Lewis",
        email: "max@example.com",
        password: "the old password",
    })
    .await?;

    let response = app.post("/register").form(FORM).await;
    response.assert_redirect_to("/login").assert_guest();

    app.get("/login")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("registered_email", "max@example.com");

    app.assert_database_count("users", 1).await;
    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Lewis");
    assert!(hash::check("the old password", &user.password).await);

    Ok(())
}

#[laravel::test]
async fn registering_with_invalid_input_creates_no_account(app: Application) {
    app.post("/register")
        .form([
            ("name", ""),
            ("email", "not an email address"),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_invalid(&["name", "email", "password"]);

    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = closed)]
async fn nobody_can_register_when_registration_is_closed(app: Application) {
    app.get("/register")
        .await
        .assert_inertia()
        .component("auth/Register")
        .equals("registration_open", false);

    app.post("/register").form(FORM).await.assert_status(403);

    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = closed)]
async fn existing_players_can_log_in_when_registration_is_closed(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn registering_is_throttled(app: Application) {
    for _ in 0..10 {
        app.post("/register").await.assert_invalid(&["email"]);
    }

    app.post("/register").form(FORM).await.assert_status(429);

    app.assert_database_count("users", 0).await;
}
