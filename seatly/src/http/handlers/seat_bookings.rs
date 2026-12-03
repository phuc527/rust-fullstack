use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;

use crate::models::{Seat, SeatStatus};

// "Đặt ghế" không phải CRUD của Seat → tách sub-resource `seat_bookings` với action `store`
// thay vì thêm hàm `book` vào handlers/seats.rs.
//
// `seat: Seat` = route model binding: `{seat}` trong URL → framework tự `Seat::find`, không có thì 404.
// `mut`: biến mặc định bất biến; `update!` cần sửa `seat` tại chỗ nên phải khai báo `mut`.
pub async fn store(inertia: Inertia, mut seat: Seat) -> laravel::Result<HttpResponse> {
    if !seat.is_free() {
        return Ok(inertia.flash("toast", format!("Ghế {} không còn trống", seat.label)).back());
    }

    update!(seat { status: SeatStatus::Booked }).await?;

    Ok(inertia.flash("toast", format!("Đã đặt ghế {}", seat.label)).back())
}
