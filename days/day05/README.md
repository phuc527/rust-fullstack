# Day 5 — Error JSON: `IntoResponse`, `From`, toán tử `?`

**Kết quả:** API trả lỗi dạng JSON `{"code","message"}` thay vì chỉ status trống. Web hiển thị luôn `message` của server, nên phân biệt được "đang giữ", "đã đặt" và "chưa được đặt".

```sh
cd days/day05
docker compose up --build
curl -i -X POST localhost:8080/api/seats/C5/book
# 409 {"code":"seat_held","message":"Ghế đang có người giữ"}
```

## Thay đổi so với Day 4
| File | Mới |
|---|---|
| `api/src/error.rs` | **mới**: `enum AppError` + `impl IntoResponse` + `impl From<SeatStatus>` |
| `api/src/routes/seats.rs` | `Result<_, StatusCode>` → `Result<_, AppError>`, `seat.book()?` |
| `api/tests/seats_api.rs` | kiểm cả body: `"code":"seat_booked"`, `seat_free`, `seat_held`, `seat_not_found` |
| `web/src/models.rs` | `struct ApiError { code, message }` |
| `web/src/api.rs` | gom vào `seat_or_error()`: lỗi thì đọc `message` từ server |
| `web/tests/models.rs` | + `parse_error_json` |

| Tình huống | Status | `code` |
|---|---|---|
| Ghế không tồn tại | 404 | `seat_not_found` |
| Đặt ghế đang giữ | 409 | `seat_held` |
| Đặt ghế đã đặt | 409 | `seat_booked` |
| Gỡ ghế đang trống | 409 | `seat_free` |

## Khái niệm chốt hôm nay
- **Trait** ≈ interface của TS. `impl IntoResponse for AppError` giống `class AppError implements IntoResponse`.
- **`IntoResponse`**: kiểu nào implement trait này thì handler trả về được. Chỉ có 1 chỗ biến lỗi thành status + JSON (≈ error middleware của Express).
- **Enum variant mang dữ liệu**: `SeatUnavailable(SeatStatus)`. Nó giống discriminated union của TS, kiểu `{ kind: 'unavailable', status }`.
- **`From<A> for B`** giúp toán tử `?` tự chuyển đổi kiểu lỗi. `seat.book()?` trả `Err(SeatStatus)`, và `?` đổi nó thành `Err(AppError)` mà không cần `map_err` ở từng handler.
- **Toán tử `?`** = "Err thì return ngay, Ok thì lấy giá trị". Nó giống `throw`, nhưng lỗi nằm trong kiểu trả về nên không thể quên xử lý.
- **`code` vs `message`**: `code` để máy so sánh (dùng cho test, i18n), `message` để người đọc.

## So với Node
```js
class AppError extends Error { constructor(status, code, message) { ... } }
app.use((err, req, res, next) => res.status(err.status).json({ code: err.code, message: err.message }));
// quên next(err) trong async handler → request treo. Rust: kiểu trả về bắt buộc.
```

## Tự kiểm tra
1. Xóa `impl From<SeatStatus> for AppError` thì `seat.book()?` báo lỗi gì? Sửa bằng `map_err` thế nào?
2. Thêm `SeatStatus::Sold` thì compiler bắt sửa ở `error.rs` không? Vì sao?
3. Đổi `match self` trong `into_response` thành `_ => ...` cho nhánh Free. Lợi gì, mất gì?
4. `docker compose stop api` rồi click ghế thì thấy gì? Ai trả 502, có phải JSON không?
5. `cd api && cargo test` (3 unit + 3 integration), `cd web && cargo test --test models` (3).
