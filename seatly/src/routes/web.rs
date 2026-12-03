use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{seat_bookings, seats, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", seats::index);
    route.get("/seats", seats::index);
    route.post("/seats/{seat}/booking", seat_bookings::store);
    route.delete("/seats/{seat}/booking", seat_bookings::destroy);
    route.get("/welcome", welcome::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
