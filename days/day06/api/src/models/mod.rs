// Model giờ nằm ở crate `shared`. Re-export để code cũ vẫn `use crate::models::Seat` như trước.
pub use shared::{ApiError, Seat, SeatStatus};
