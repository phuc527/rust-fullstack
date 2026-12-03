use laravel::auth::Authenticated;
use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

use crate::models::{Order, Show, User};

// Giỏ ghế gửi lên 1 lần: `seat_ids: Vec<i64>` ≈ z.array(z.number()).min(1).max(8).
// Validate TRƯỚC handler: rỗng / quá 8 / trùng id → redirect back kèm lỗi, handler không chạy.
#[laravel::input]
#[validate(anyone)]
pub struct PlaceOrder {
    #[validate(min_items(1), max_items(8), distinct)]
    seat_ids: Vec<i64>,
}

pub async fn store(
    inertia: Inertia,
    user: Authenticated<User>,
    show: Show,
    Valid(form): Valid<PlaceOrder>,
) -> laravel::Result<HttpResponse> {
    Ok(match Order::place(user.id, &show, &form.seat_ids).await? {
        Ok((order, seats)) => {
            let labels = seats.iter().map(|s| s.label.as_str()).collect::<Vec<_>>().join(", ");
            inertia
                .flash("toast", format!("Đã đặt {labels} — tổng {} đ", order.total))
                .back()
        }
        Err(error) => inertia.flash("error", error.to_string()).back(),
    })
}
