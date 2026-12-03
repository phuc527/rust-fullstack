use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

// Model (M). #[model] sinh sẵn query/find/create ≈ Prisma model. Bảng mặc định: `seats`.
#[model]
pub struct Seat {
    pub id: i64,
    pub label: String,
    pub row: String,
    pub number: i32,
    #[default]
    pub status: SeatStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Seat {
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
