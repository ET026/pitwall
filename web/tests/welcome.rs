use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");
}

#[laravel::test]
async fn pages_use_the_pitwall_favicon(app: Application) {
    app.get("/").await.assert_head().link("icon", "/favicon.svg");
}

fn over_http() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "http://192.168.1.20:8000")
        .create()
}

fn over_https() -> Application {
    app::testing::configure()
        .with_env("APP_URL", "https://pitwall.example.com")
        .create()
}

// Inertia can't open another page if it has to encrypt the history without HTTPS.
#[laravel::test(app = over_http)]
async fn history_is_not_encrypted_over_plain_http(app: Application) {
    app.get("/").await.assert_dont_see("\"encryptHistory\":true");
}

#[laravel::test(app = over_https)]
async fn history_is_encrypted_over_https(app: Application) {
    app.get("/").await.assert_see("\"encryptHistory\":true");
}
