use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::models::SeatStatus;

// Một enum gom mọi lỗi của API (≈ class AppError extends Error + error middleware trong Express).
// Handler chỉ cần trả Err(AppError::...) — việc đổi thành status + JSON nằm DUY NHẤT ở đây.
#[derive(Debug, PartialEq)]
pub enum AppError {
    SeatNotFound,
    SeatUnavailable(SeatStatus), // variant mang dữ liệu: biết ghế đang ở trạng thái nào
}

// Body lỗi gửi về client: {"code":"seat_held","message":"..."}
#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
}

// IntoResponse = trait "biết tự biến thành HTTP response" (≈ res.status(..).json(..)).
// Implement nó → Axum chấp nhận AppError làm kiểu lỗi của handler.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            AppError::SeatNotFound => (StatusCode::NOT_FOUND, "seat_not_found", "Không tìm thấy ghế"),
            AppError::SeatUnavailable(SeatStatus::Held) => {
                (StatusCode::CONFLICT, "seat_held", "Ghế đang có người giữ")
            }
            AppError::SeatUnavailable(SeatStatus::Booked) => {
                (StatusCode::CONFLICT, "seat_booked", "Ghế đã có người đặt")
            }
            AppError::SeatUnavailable(SeatStatus::Free) => {
                (StatusCode::CONFLICT, "seat_free", "Ghế này chưa được đặt")
            }
        };
        // Tuple (StatusCode, Json) cũng implement IntoResponse → ghép lại là xong.
        (status, Json(ErrorBody { code, message })).into_response()
    }
}

// From = chuyển đổi tự động. Có cái này thì `seat.book()?` tự đổi
// Err(SeatStatus) → Err(AppError) — không cần map_err ở từng handler.
impl From<SeatStatus> for AppError {
    fn from(status: SeatStatus) -> Self {
        AppError::SeatUnavailable(status)
    }
}
