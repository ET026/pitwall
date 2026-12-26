use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::registration::Registration;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            auth => json!({ "user": user.map(|user| json!({ "name": user.name })) }),
            registration_open => laravel::config().section::<Registration>().open,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        // With `clear_history` on logout, the back button can't bring back a logged-in page. Browsers can
        // only encrypt over HTTPS. Over plain HTTP, asking for it would break every link and form.
        config.encrypt_history(laravel::config().app.url.starts_with("https://"))
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
