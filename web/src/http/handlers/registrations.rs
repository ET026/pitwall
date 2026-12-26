use laravel::config::Section;
use laravel::hash::{self, Password};
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::prelude::*;

use crate::config::registration::Registration;
use crate::http::handlers::sessions;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", ())
}

/// The answer is the same whether or not the email address already had an account. That is why there
/// is no `unique` rule here, and why the new player still has to log in. Someone can still find out by
/// logging in with the password they just chose. Only verifying email addresses would prevent that.
pub async fn store(registration: Section<Registration>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    laravel::abort_unless(registration.open, 403)?;

    // Hashed up front, because skipping this slow step for a known address would show in the response time.
    let password = hash::make(&form.password).await?;

    User::first_or_create(
        User::email.eq(&form.email),
        create!(User {
            name: &form.name,
            password,
            ..
        }),
    )
    .await?;

    inertia::flash("registered_email", &form.email)?;

    Ok(redirect!(sessions::create))
}
