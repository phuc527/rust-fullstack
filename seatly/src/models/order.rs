use laravel::db;
use laravel::model::{create, model, update};
use laravel::time::Timestamp;

use crate::models::{BookingError, Seat, SeatStatus, Show};

// 1 đơn đặt nhiều ghế. Tổng tiền tính ở SERVER từ giá suất, không tin số tiền client gửi lên.
#[model]
pub struct Order {
    pub id: i64,
    pub user_id: u64,
    pub show_id: i64,
    pub total: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Order {
    // "Tất cả hoặc không": 1 ghế bận → rollback, KHÔNG ghế nào bị đặt, không có đơn nửa vời.
    pub async fn place(
        user_id: u64,
        show: &Show,
        seat_ids: &[i64],
    ) -> laravel::Result<Result<(Order, Vec<Seat>), BookingError>> {
        db::transaction(async |_| {
            // Khóa các ghế theo thứ tự id: 2 đơn cùng tranh A1 + A2 luôn khóa A1 trước
            // → không có cảnh đơn 1 giữ A1 chờ A2, đơn 2 giữ A2 chờ A1 (deadlock).
            let seats = show
                .seats()
                .filter(Seat::id.is_in(seat_ids.to_vec()))
                .order_by(Seat::id.asc())
                .lock_for_update()
                .get()
                .await?;

            // Thiếu ghế = có id không tồn tại hoặc thuộc suất khác.
            if seats.len() != seat_ids.len() {
                return Ok(Err(BookingError::WrongShow));
            }
            // `?` trong closure trả Result<(), BookingError>: ghế đầu tiên không trống → dừng.
            if let Err(error) = seats.iter().try_for_each(Seat::check_bookable) {
                return Ok(Err(error));
            }

            let total = show.price * seats.len() as i32;
            let order = create!(Order {
                user_id,
                show_id: show.id,
                total,
            })
            .await?;

            // `into_iter` lấy quyền sở hữu từng ghế để sửa (`mut seat`) rồi gom lại.
            let mut booked = Vec::with_capacity(seats.len());
            for mut seat in seats {
                update!(seat {
                    status: SeatStatus::Booked,
                    order_id: Some(order.id),
                })
                .await?;
                booked.push(seat);
            }

            Ok(Ok((order, booked)))
        })
        .await
    }
}
