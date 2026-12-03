use laravel::db;
use laravel::model::{model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

// Model (M). #[model] sinh sẵn query/find/create ≈ Prisma model. Bảng mặc định: `seats`.
#[model]
pub struct Seat {
    pub id: i64,
    pub show_id: i64,
    pub label: String,
    pub row: String,
    pub number: i32,
    #[default]
    pub status: SeatStatus,
    // Option<i64> ≈ `number | null` trong TS: ghế trống chưa thuộc đơn nào.
    #[default]
    pub order_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Seat {
    pub async fn book(id: i64) -> laravel::Result<Result<Seat, BookingError>> {
        Self::transition(id, Seat::check_bookable, SeatStatus::Booked).await
    }

    pub async fn cancel(id: i64) -> laravel::Result<Result<Seat, BookingError>> {
        Self::transition(id, Seat::check_cancellable, SeatStatus::Free).await
    }

    // Đọc → kiểm tra → ghi PHẢI nằm trong 1 transaction có khóa hàng (SELECT ... FOR UPDATE).
    // Không khóa: 2 request cùng đọc "free" rồi cùng ghi "booked" → 2 người cùng "đặt được" 1 ghế.
    // Có khóa: request thứ 2 phải ĐỢI request 1 commit, rồi đọc lại thấy "booked" → bị từ chối.
    //
    // Kiểu trả về 2 lớp: lớp ngoài laravel::Result = lỗi hệ thống (DB sập → `?` → 500),
    // lớp trong Result<Seat, BookingError> = lỗi nghiệp vụ (ghế bận → báo người dùng).
    // `check: fn(&Seat) -> ...` = truyền HÀM như tham số (≈ callback trong JS).
    async fn transition(
        id: i64,
        check: fn(&Seat) -> Result<(), BookingError>,
        to: SeatStatus,
    ) -> laravel::Result<Result<Seat, BookingError>> {
        db::transaction(async |_| {
            let mut seat = Seat::query()
                .filter(Seat::id.eq(id))
                .lock_for_update()
                .first_or_fail()
                .await?;

            if let Err(error) = check(&seat) {
                return Ok(Err(error));
            }

            // Đặt/gỡ lẻ từng ghế không thuộc đơn nào → luôn xóa order_id.
            update!(seat {
                status: to,
                order_id: None
            })
            .await?;
            Ok(Ok(seat))
        })
        .await
    }

    // Result<(), BookingError> thay cho bool: Err mang LÝ DO (đang giữ? đã đặt?) chứ không chỉ "không được".
    // `&self` = mượn để đọc → caller vẫn dùng `seat` sau đó.
    pub fn check_bookable(&self) -> Result<(), BookingError> {
        match self.status {
            SeatStatus::Free => Ok(()),
            SeatStatus::Held => Err(BookingError::Held(self.label.clone())),
            SeatStatus::Booked => Err(BookingError::AlreadyBooked(self.label.clone())),
        }
    }

    pub fn check_cancellable(&self) -> Result<(), BookingError> {
        match self.status {
            SeatStatus::Booked => Ok(()),
            SeatStatus::Free | SeatStatus::Held => Err(BookingError::NotBooked(self.label.clone())),
        }
    }
}

// Lỗi nghiệp vụ ≈ class BookingError extends Error. `thiserror` sinh `impl Display` từ #[error("...")]
// → `error.to_string()` ra câu thông báo, `{0}` là giá trị bên trong variant.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum BookingError {
    #[error("Ghế {0} đang có người giữ")]
    Held(String),
    #[error("Ghế {0} đã có người đặt")]
    AlreadyBooked(String),
    #[error("Ghế {0} chưa được đặt")]
    NotBooked(String),
    #[error("Có ghế không thuộc suất chiếu này")]
    WrongShow,
}

// enum ≈ TS union 'free' | 'held' | 'booked', nhưng `match` bắt buộc xử lý đủ mọi trường hợp.
// Derive `Enum`: lưu vào cột text bằng tên serde ("free", "held", "booked").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SeatStatus {
    Free,
    Held,
    Booked,
}
