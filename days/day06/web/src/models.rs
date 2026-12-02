// Model lấy từ crate `shared` (cùng kiểu với api). Re-export để `use crate::models::Seat` không đổi.
pub use shared::{ApiError, Seat, SeatStatus};

// class()/label() là chuyện của UI → không nhét vào shared.
// Nhưng Rust cấm `impl SeatStatus { ... }` ở crate khác (orphan rule: chỉ crate định nghĩa kiểu
// mới thêm method trực tiếp được). Cách hợp lệ: tự định nghĩa trait rồi impl cho kiểu ngoài
// (≈ module augmentation trong TS, nhưng phải `use` trait mới gọi được).
pub trait StatusView {
    fn class(self) -> &'static str;
    fn label(self) -> &'static str;
}

impl StatusView for SeatStatus {
    fn class(self) -> &'static str {
        match self {
            SeatStatus::Free => "free",
            SeatStatus::Held => "held",
            SeatStatus::Booked => "booked",
        }
    }

    fn label(self) -> &'static str {
        match self {
            SeatStatus::Free => "Trống",
            SeatStatus::Held => "Đang giữ",
            SeatStatus::Booked => "Đã đặt",
        }
    }
}
