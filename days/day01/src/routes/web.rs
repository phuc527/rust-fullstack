use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{seats, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/seats", seats::index);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
