# Day 5 — Chống đặt trùng: transaction, `SELECT … FOR UPDATE`, optimistic UI

**Kết quả:** 2 người bấm cùng 1 ghế cùng lúc → chỉ 1 người đặt được, người kia nhận "Ghế A5 đã có người đặt". Trên UI, ghế đổi màu **ngay khi click** (không đợi server), bị khóa trong lúc chờ, server từ chối thì hiện lại đúng trạng thái thật.

```sh
cd seatly
npm run dev
cargo test seats    # 9 test
```

## Vấn đề: race condition (Day 3–4 còn lỗi này)
```
Request 1: đọc A5 = free ─┐
Request 2: đọc A5 = free ─┤  cả hai cùng thấy "trống"
Request 1: ghi booked    ─┤
Request 2: ghi booked    ─┘  → 2 người cùng "đặt được" 1 ghế ❌
```
## Cách sửa: khóa hàng trong transaction
```
Request 1: BEGIN; SELECT … FOR UPDATE (khóa A5) → free → ghi booked → COMMIT (mở khóa)
Request 2: BEGIN; SELECT … FOR UPDATE → ĐỢI… → (sau commit) đọc booked → từ chối ✅
```

## Thay đổi so với Day 4
| File | Mới |
|---|---|
| `src/models/seat.rs` | `Seat::book(id)`, `Seat::cancel(id)` → `transition(id, check, to)`: `db::transaction` + `lock_for_update()` |
| `src/http/handlers/seat_bookings.rs` | handler chỉ `match Seat::book(id).await?` → flash; không còn tự kiểm tra + `update!` |
| `resources/js/pages/Seats/Index.tsx` | state `pending`: đổi màu ngay, `disabled` + `aria-busy` + mờ khi chờ, `onFinish` xóa pending |
| `tests/seats.rs` | + `second_booking_of_same_seat_is_rejected` |

## Khái niệm chốt hôm nay
- **`db::transaction(async |_| { ... })`**: closure trả `Ok` → COMMIT, trả `Err` → ROLLBACK. ≈ `prisma.$transaction(async tx => ...)`.
- **`lock_for_update()`** → SQL `SELECT … FOR UPDATE`: khóa hàng tới khi transaction kết thúc. Request khác muốn khóa cùng hàng phải **đợi**.
- **`Result` lồng nhau** `laravel::Result<Result<Seat, BookingError>>`:
  - lớp ngoài = lỗi **hệ thống** (DB sập) → `?` → 500
  - lớp trong = lỗi **nghiệp vụ** (ghế bận) → báo người dùng
  - `Ok(Err(e))` nghĩa là "hệ thống chạy tốt, nhưng nghiệp vụ từ chối" — vẫn COMMIT (không có gì để rollback).
- **Truyền hàm làm tham số** `check: fn(&Seat) -> Result<…>`: `Seat::check_bookable` / `Seat::check_cancellable` là giá trị, truyền vào như callback. Gộp `book` + `cancel` vào 1 `transition`.
- **`async` closure** `async |_| { … }`: closure trả future (Rust 2024).
- **Optimistic UI**: tin là sẽ thành công, cập nhật UI trước; server là "nguồn sự thật" cuối cùng — props mới sau redirect ghi đè state tạm.
- **Destructuring bỏ key** `({ [id]: _done, ...rest }) => rest` ≈ `delete` nhưng không đột biến object.

## Giới hạn của test (quan trọng)
`cargo test` chạy mỗi test trên **1 kết nối DB** (để reset dữ liệu), nên 2 lượt `Seat::book` không bao giờ chạy song song thật → test **không chứng minh** được khóa. Đã kiểm bằng log Postgres: câu lệnh thật là
```sql
select "seats".* from "seats" where "seats"."id" = $1 limit 1 for update
```

## Tự thấy khóa hoạt động (2 cửa sổ terminal)
```sh
# Terminal 1: giữ khóa ghế A1 trong 15 giây
docker exec -it seatly-pg psql -U postgres -d laravel -c "BEGIN; SELECT * FROM seats WHERE label='A1' FOR UPDATE; SELECT pg_sleep(15); UPDATE seats SET status='booked' WHERE label='A1'; COMMIT;"
# Trong 15 giây đó: mở trang, click A1 → ghế mờ (đang chờ) …
# Hết 15 giây: Terminal 1 commit → trang báo "Ghế A1 đã có người đặt"
```

## Tự kiểm tra
1. Bỏ `.lock_for_update()` rồi làm lại bài 2 terminal ở trên → kết quả khác gì?
2. Vì sao `Ok(Err(error))` mà không phải `Err(error)` trong closure transaction? (gợi ý: kiểu lỗi của closure là `laravel::Error`)
3. Đổi `check: fn(&Seat) -> …` thành closure `|s| s.check_bookable()` khi gọi → có compile không?
4. Click nhanh 2 lần vào 1 ghế → lần 2 có gửi request không? Vì sao?
5. Đổi `onFinish` thành `onSuccess` → khi server lỗi 500 thì ghế kẹt ở trạng thái nào?
