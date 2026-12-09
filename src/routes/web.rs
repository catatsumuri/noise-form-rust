use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{updates, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/updates/{slug}", updates::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
