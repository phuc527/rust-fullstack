use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Seat;

// Suất chiếu. 1 Show có nhiều Seat (1-n) qua cột seats.show_id.
// #[has_many]: `show.seats()` trả query đã lọc sẵn theo suất này ≈ Prisma `show.seats`.
#[model]
pub struct Show {
    pub id: i64,
    pub title: String,
    pub starts_at: Timestamp,
    // Giá 1 ghế (VND). #[default] → tạo suất không ghi giá thì lấy mặc định của DB (90.000).
    #[default]
    pub price: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub seats: HasMany<Seat>,
}
