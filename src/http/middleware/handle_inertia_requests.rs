use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        // Mirrors the PHP shared props for a guest; this port has no login.
        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": Value::Null }),
            sidebarOpen => true,
            lang => Vec::<Value>::new(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
