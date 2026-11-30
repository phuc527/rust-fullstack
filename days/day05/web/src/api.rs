// Lớp gọi HTTP (≈ src/api/seats.ts). Component không gọi fetch trực tiếp.
use gloo_net::http::{Request, Response};

use crate::models::{ApiError, Seat};

pub async fn fetch_seats() -> Result<Vec<Seat>, String> {
    let res = Request::get("/api/seats")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    res.json::<Vec<Seat>>().await.map_err(|e| e.to_string())
}

pub async fn book_seat(id: &str) -> Result<Seat, String> {
    let res = Request::post(&format!("/api/seats/{id}/book")).send().await;
    seat_or_error(res).await
}

pub async fn cancel_seat(id: &str) -> Result<Seat, String> {
    let res = Request::delete(&format!("/api/seats/{id}/book")).send().await;
    seat_or_error(res).await
}

// Day 4: mỗi hàm tự đoán thông điệp theo status. Day 5: server gửi `message` → hiển thị luôn.
// ≈ if (!res.ok) throw new Error((await res.json()).message)
async fn seat_or_error(res: Result<Response, gloo_net::Error>) -> Result<Seat, String> {
    let res = res.map_err(|e| e.to_string())?;
    if res.ok() {
        return res.json::<Seat>().await.map_err(|e| e.to_string());
    }
    let status = res.status();
    // Body không phải error JSON (vd nginx 502 trả HTML) → fallback.
    match res.json::<ApiError>().await {
        Ok(err) => Err(err.message),
        Err(_) => Err(format!("Lỗi HTTP {status}")),
    }
}
