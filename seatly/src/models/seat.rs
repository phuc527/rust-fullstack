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
    // `&self` = MƯỢN để đọc, không lấy quyền sở hữu → caller vẫn dùng `seat` sau đó.
    pub fn is_free(&self) -> bool {
        self.status == SeatStatus::Free
    }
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
