use axum::{
    Json,
    extract::{Path, State},
};

use crate::{error::AppError, models::Seat, state::AppState};

// Extractor = tham số handler, Axum tự lấy từ request (≈ req.params, req.app.locals).
pub async fn list(State(state): State<AppState>) -> Json<Vec<Seat>> {
    Json(state.lock().unwrap().clone())
}

// POST /api/seats/{id}/book
// Day 4: Result<_, StatusCode> → client chỉ thấy 409. Day 5: Result<_, AppError> → JSON có `code`.
pub async fn book(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Seat>, AppError> {
    let mut seats = state.lock().unwrap();
    let seat = seats
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or(AppError::SeatNotFound)?;
    // `?` + From<SeatStatus> for AppError: Err(Held) → Err(AppError::SeatUnavailable(Held)).
    seat.book()?;
    Ok(Json(seat.clone()))
}

// DELETE /api/seats/{id}/book — gỡ đặt.
// ponytail: chưa có user nên ai cũng gỡ được; Day auth sẽ chỉ cho chủ ghế gỡ.
pub async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Seat>, AppError> {
    let mut seats = state.lock().unwrap();
    let seat = seats
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or(AppError::SeatNotFound)?;
    seat.cancel()?;
    Ok(Json(seat.clone()))
}
