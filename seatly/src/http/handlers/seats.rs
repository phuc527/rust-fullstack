use laravel::inertia::{self, Page, props};

use crate::models::Seat;

// Controller (C): lấy dữ liệu rồi render View "Seats/Index" ≈ res.render('seats/index', { seats }).
pub async fn index() -> laravel::Result<Page> {
    let seats = Seat::query()
        .order_by(Seat::row.asc())
        .order_by(Seat::number.asc())
        .get()
        .await?;

    Ok(inertia::render("Seats/Index", props! { seats }))
}
