use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");
}

#[laravel::test]
async fn pages_use_the_pitwall_favicon(app: Application) {
    app.get("/").await.assert_head().link("icon", "/favicon.svg");
}
