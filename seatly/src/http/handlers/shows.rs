use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Seat, SeatStatus, Show};

// Dữ liệu gửi cho trang danh sách: chỉ những gì UI cần (≈ DTO / select fields).
#[derive(Serialize)]
struct ShowCard {
    id: i64,
    title: String,
    starts_at: Timestamp,
    free_seats: u64,
}

pub async fn index() -> laravel::Result<Page> {
    let shows = Show::query()
        .with_count(Show::seats.query(|seats| seats.filter(Seat::status.eq(SeatStatus::Free))))
        .order_by(Show::starts_at.asc())
        .get()
        .await?;

    // into_iter().map(..).collect() ≈ shows.map(...) trong JS, nhưng `into_iter` LẤY QUYỀN SỞ HỮU
    // từng `show` → move `title` sang ShowCard được, không cần clone.
    let shows: Vec<ShowCard> = shows
        .into_iter()
        .map(|show| ShowCard {
            free_seats: show.seats.count(),
            id: show.id,
            title: show.title,
            starts_at: show.starts_at,
        })
        .collect();

    Ok(inertia::render("Shows/Index", props! { shows }))
}

// `show: Show` = route model binding cho `/shows/{show}`.
pub async fn show(show: Show) -> laravel::Result<Page> {
    let seats = show
        .seats()
        .order_by(Seat::row.asc())
        .order_by(Seat::number.asc())
        .get()
        .await?;

    Ok(inertia::render("Shows/Show", props! { show, seats }))
}
