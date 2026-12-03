use laravel::inertia::{HttpResponse, Inertia};

use crate::models::Seat;

// Sub-resource "booking" của Seat: tạo booking = `store` (POST), gỡ booking = `destroy` (DELETE).
// `seat: Seat` = route model binding → 404 nếu không có. Việc đặt/gỡ thật nằm trong
// Seat::book / Seat::cancel (transaction + khóa hàng), handler chỉ dịch kết quả ra flash.
pub async fn store(inertia: Inertia, seat: Seat) -> laravel::Result<HttpResponse> {
    // `?` bóc lớp ngoài (lỗi hệ thống → 500); `match` xử lý lớp trong (lỗi nghiệp vụ).
    Ok(match Seat::book(seat.id).await? {
        Ok(seat) => inertia.flash("toast", format!("Đã đặt ghế {}", seat.label)).back(),
        Err(error) => inertia.flash("error", error.to_string()).back(),
    })
}

pub async fn destroy(inertia: Inertia, seat: Seat) -> laravel::Result<HttpResponse> {
    Ok(match Seat::cancel(seat.id).await? {
        Ok(seat) => inertia.flash("toast", format!("Đã gỡ đặt ghế {}", seat.label)).back(),
        Err(error) => inertia.flash("error", error.to_string()).back(),
    })
}
