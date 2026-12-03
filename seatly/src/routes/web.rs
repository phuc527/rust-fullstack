use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{seat_bookings, shows, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", shows::index);
    route.get("/shows/{show}", shows::show);
    route.post("/seats/{seat}/booking", seat_bookings::store);
    route.delete("/seats/{seat}/booking", seat_bookings::destroy);
    route.get("/welcome", welcome::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
