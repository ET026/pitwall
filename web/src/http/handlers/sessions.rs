use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::welcome;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", ())
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}|{}", login.email, login.request().ip());

    // Counted before the password is checked, so that simultaneous guesses can't all slip through.
    if let Err(throttled) = rate_limit::attempt(&key, Limit::per_minute(5)).await? {
        let seconds = throttled.retry_after().as_secs().max(1);

        invalid!(email => format!("Too many login attempts. Try again in {seconds} seconds."));
    }

    auth.attempt(&login.email, &login.password)
        .remember(login.remember)
        .await?;

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(welcome::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(welcome::show))
}
