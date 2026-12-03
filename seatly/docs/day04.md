# Day 4 — Gỡ đặt + lỗi nghiệp vụ: `Result`, `enum` lỗi, `thiserror`

**Kết quả:** click ghế đỏ → gỡ đặt (về trắng). Lỗi nghiệp vụ hiện khung đỏ với **lý do cụ thể** ("Ghế C5 đang có người giữ", "Ghế A1 chưa được đặt"…).

```sh
cd seatly
npm run dev
cargo test seats    # 8 test
```

## Thay đổi so với Day 3
| File | Mới |
|---|---|
| `src/models/seat.rs` | `is_free()` → `check_bookable()` / `check_cancellable()` trả `Result<(), BookingError>`; + `enum BookingError` |
| `src/http/handlers/seat_bookings.rs` | + `destroy` (gỡ đặt); `if let Err(error) = ...` → flash `error` |
| `src/routes/web.rs` | `route.delete("/seats/{seat}/booking", seat_bookings::destroy)` |
| `resources/js/pages/Seats/Index.tsx` | `toggle()`: trống → POST, đã đặt → DELETE; khung lỗi `role="alert"` |
| `tests/seats.rs` | + gỡ ghế đã đặt, gỡ ghế trống, test thẳng `BookingError` |

## Khái niệm chốt hôm nay
- **`Result<T, E>`** thay `bool`: `Ok(())` = được, `Err(BookingError::Held(..))` = không được **và vì sao**. `bool` chỉ nói "không".
- **Enum lỗi mang dữ liệu**: `Held(String)` giữ nhãn ghế bên trong ≈ TS discriminated union `{ kind: 'held', label: string }`.
- **`thiserror`**: `#[error("Ghế {0} đang có người giữ")]` sinh sẵn `impl Display` → `error.to_string()` ra câu thông báo. Không phải tự viết `match` để tạo chuỗi.
- **Trait `Display`** ≈ `toString()` của JS; `Debug` ≈ `console.log` cho dev; `PartialEq` để `assert_eq!` so sánh được.
- **`if let Err(error) = x`**: chỉ xử lý nhánh lỗi, bỏ qua `Ok`. Gọn hơn `match` khi chỉ quan tâm 1 nhánh.
- **`.clone()`**: `self.label` là `String` nằm trong `self` (đang mượn `&self`) → muốn bỏ vào lỗi thì phải copy ra. Không clone thì compile lỗi "cannot move out of borrowed content".
- **`unwrap_err()`**: lấy giá trị `Err` ra (panic nếu là `Ok`) — chỉ dùng trong test.
- **Lỗi nghiệp vụ vs lỗi hệ thống**: ghế bận → flash thông báo, ở lại trang (UX tốt). Lỗi DB → `?` → 500. Ghế không tồn tại → 404 (route model binding).

## So với TS
```ts
class BookingError extends Error {}
function checkBookable(seat: Seat): void {
  if (seat.status === 'held') throw new BookingError(`Ghế ${seat.label} đang có người giữ`);
  if (seat.status === 'booked') throw new BookingError(`Ghế ${seat.label} đã có người đặt`);
}
// Caller quên try/catch → crash. Rust: Result nằm trong kiểu trả về, quên xử lý → compiler cảnh báo.
```

## Tự kiểm tra
1. Bỏ `.clone()` trong `check_bookable` → compiler nói gì?
2. Thêm variant `SeatStatus::Sold` → `match` nào lỗi compile? (gợi ý: cả 2 hàm `check_*`)
3. Trong `store`, bỏ `if let` và gọi `seat.check_bookable();` không dùng kết quả → có warning gì? (`unused Result`)
4. Đổi `#[error("Ghế {0} đang có người giữ")]` → test nào fail?
5. `curl -X DELETE http://127.0.0.1:8000/seats/1/booking -i` → status gì? Vì sao? (gợi ý: CSRF)
