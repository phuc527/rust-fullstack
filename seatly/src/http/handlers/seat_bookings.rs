use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;

use crate::models::{Seat, SeatStatus};

// Sub-resource "booking" của Seat: tạo booking = `store` (POST), gỡ booking = `destroy` (DELETE).
// `seat: Seat` = route model binding: `{seat}` trong URL → framework tự tìm, không có thì 404.
pub async fn store(inertia: Inertia, mut seat: Seat) -> laravel::Result<HttpResponse> {
    // `if let Err(e) = ...`: chỉ chạy khối khi là Err ≈ `catch (e)` nhưng không cần throw.
    if let Err(error) = seat.check_bookable() {
        return Ok(inertia.flash("error", error.to_string()).back());
    }

    update!(seat { status: SeatStatus::Booked }).await?;

    Ok(inertia.flash("toast", format!("Đã đặt ghế {}", seat.label)).back())
}

pub async fn destroy(inertia: Inertia, mut seat: Seat) -> laravel::Result<HttpResponse> {
    if let Err(error) = seat.check_cancellable() {
        return Ok(inertia.flash("error", error.to_string()).back());
    }

    update!(seat { status: SeatStatus::Free }).await?;

    Ok(inertia.flash("toast", format!("Đã gỡ đặt ghế {}", seat.label)).back())
}
