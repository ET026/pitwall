use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{registrations, sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/register", registrations::create)
            .with_head(Head::new().title("Register"));
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("register"));

        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        // The handler limits guesses for one account. This limits one client trying many accounts.
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(30).bucket("login"));
    });

    route.post("/logout", sessions::destroy).middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
