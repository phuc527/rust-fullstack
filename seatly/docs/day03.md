# Day 3 — Đặt ghế: route model binding, `&self` / `mut`, sub-resource

**Kết quả:** click ghế trống → ghế chuyển đỏ + thông báo "Đã đặt ghế A2". Ghế đang giữ / đã đặt bị khóa (không bấm được).

```sh
cd seatly
npm run dev    # http://127.0.0.1:8000
```

## Luồng 1 lần click
```
React <button onClick> → router.post('/seats/12/booking')
  → route.post("/seats/{seat}/booking", seat_bookings::store)
  → framework tìm Seat id=12 (không có → 404)
  → store(): ghế trống? → update! status = booked → flash "Đã đặt ghế A2" → redirect back
  → Inertia tải lại props của trang → ghế đỏ, toast hiện
```

## Thay đổi so với Day 2
| File | Mới |
|---|---|
| `src/http/handlers/seat_bookings.rs` | **mới**: `store(inertia, mut seat)` |
| `src/routes/web.rs` | `route.post("/seats/{seat}/booking", seat_bookings::store)` |
| `src/models/seat.rs` | `impl Seat { fn is_free(&self) }` |
| `resources/js/pages/Seats/Index.tsx` | ghế thành `<button>`, `router.post`, `disabled` khi không trống, toast từ `flash` |
| `tests/seats.rs` | + đặt ghế trống → booked, ghế held giữ nguyên, ghế không tồn tại → 404 |

## Khái niệm chốt hôm nay
- **Route model binding**: tham số `seat: Seat` khớp với `{seat}` trong URL, framework tự query DB. ≈ middleware Express tự `findById` rồi gắn vào `req.seat`, kèm 404 nếu không có.
- **`impl Seat { ... }`**: gắn method vào struct (≈ method của class).
- **`&self`**: *mượn* để đọc. Gọi `seat.is_free()` xong vẫn dùng `seat` tiếp được.
- **`mut seat`**: biến mặc định **bất biến**. `update!(seat {...})` sửa `seat` tại chỗ nên phải khai báo `mut`. Bỏ `mut` thì compile lỗi.
- **Sub-resource thay vì custom verb**: "đặt ghế" = **tạo** một booking → `seat_bookings::store`, không thêm `seats::book`. Gỡ đặt (Day 4) sẽ là `seat_bookings::destroy`.
- **Flash**: `inertia.flash("toast", ...)` gửi thông báo cho đúng 1 lần hiển thị tiếp theo (≈ `req.flash` của connect-flash).
- **Early return**: `if !seat.is_free() { return ... }` giữ đường chính phẳng, giống guard clause trong JS.

## So với Node/Express
```js
app.post('/seats/:id/booking', async (req, res) => {
  const seat = await Seat.findByPk(req.params.id);
  if (!seat) return res.sendStatus(404);
  if (seat.status !== 'free') { req.flash('toast', 'Ghế không còn trống'); return res.redirect('back'); }
  await seat.update({ status: 'booked' });
  req.flash('toast', `Đã đặt ghế ${seat.label}`);
  res.redirect('back');
});
```

## Tự kiểm tra
1. Bỏ `mut` trước `seat` trong `store` → compiler nói gì?
2. Đổi `fn is_free(&self)` thành `fn is_free(self)` → dòng nào sau đó lỗi? Vì sao? (gợi ý: move)
3. `laravel route:list` → thấy route POST mới chưa?
4. Mở 2 tab, đặt A3 ở tab 1, rồi click A3 ở tab 2 (vẫn còn trắng) → thấy thông báo gì? Vì sao tab 2 chưa đỏ sẵn? (Day 11 làm realtime)
5. Hai người bấm **cùng lúc** vào 1 ghế thì có thể cả hai cùng "đặt được" không? (Day 5 sửa bằng transaction)
6. `cargo test seats` (5 test).
