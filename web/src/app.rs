use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, Icon, ImageType};
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{inertia, model};

use crate::config::proxies::Proxies;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_head(|head, _| {
            head.defaults(Head::new().icon(Icon::new("/favicon.svg").mime(ImageType::Svg)));
        })
        .with_middleware(|middleware, config| {
            // Without this, everyone behind a reverse proxy shares one address, and so one login limit.
            let proxies = &config.section::<Proxies>().trusted;
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_errors(|errors, _| {
            errors.render(|_: &TokenMismatch, request, _| {
                request.header("X-Inertia").is_some().then(|| {
                    Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                })
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
