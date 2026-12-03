# Day 8 — Giỏ ghế: đặt nhiều ghế trong 1 đơn

**Kết quả:** bấm nhiều ghế trống → chúng vào giỏ (màu đen); thanh dưới hiện "2 ghế · 180.000 ₫"; bấm **Đặt vé** → 1 request tạo 1 đơn. 1 ghế bận → cả đơn bị hủy, không ghế nào bị đặt.

```sh
cd seatly
laravel migrate:fresh --seed   # có 3 migration mới
npm run dev
cargo test                     # + orders 5 test
```

## Thay đổi so với Day 7
| File | Mới |
|---|---|
| `migrations/..._add_price_to_shows_table` | `shows.price` (số nguyên VND, mặc định 90.000) |
| `migrations/..._create_orders_table` | bảng `orders` (user, show, `total`) |
| `migrations/..._add_order_id_to_seats_table` | `seats.order_id` nullable → ghế thuộc đơn nào |
| `src/models/order.rs` | **mới**: `Order::place(user_id, &show, &seat_ids)` |
| `src/http/handlers/orders.rs` | **mới**: `PlaceOrder` input + `store` |
| `src/routes/web.rs` | `POST /shows/{show}/orders` (nhóm `Authenticate`) |
| `resources/js/pages/Shows/Show.tsx` | giỏ ghế + thanh tổng tiền; ghế đã đặt vẫn bấm để gỡ |
| `tests/orders.rs` | **mới** 5 test |

## Khái niệm chốt hôm nay
- **`Vec<i64>` + `#[validate(min_items(1), max_items(8), distinct)]`** ≈ `z.array(z.number()).min(1).max(8)` + không trùng. Sai → handler không chạy.
- **Tiền là số nguyên** (VND), không dùng float (`0.1 + 0.2 != 0.3`).
- **Tổng tiền tính ở server** (`show.price * số ghế`). Client chỉ gửi id ghế; số tiền client tự tính chỉ để hiển thị.
- **`orders.total` chốt lúc đặt**: sau này đổi giá suất, đơn cũ không đổi.
- **Transaction "tất cả hoặc không"**: `lock_for_update` mọi ghế → kiểm tra → tạo đơn → cập nhật ghế. Lỗi giữa chừng → rollback toàn bộ.
- **Khóa theo thứ tự `id`**: 2 đơn cùng tranh A1+A2 luôn khóa A1 trước → không deadlock.
- **`show.seats().filter(...)`**: lọc theo suất luôn → ghế suất khác bị bắt (`WrongShow`).
- **`try_for_each(Seat::check_bookable)`**: dừng ở ghế đầu tiên lỗi; truyền **method làm hàm** (`fn(&Seat) -> Result`).
- **`Option<i64>`** ≈ `number | null` cho `order_id`.
- **`Authenticated<User>`** extractor: lấy user đã đăng nhập ngay trong tham số handler.
- Request JSON (test) lỗi trả **422/401**; request của trình duyệt (Inertia) thì **redirect back kèm lỗi**.

## So với Express
```js
app.post('/shows/:id/orders', requireAuth, async (req, res) => {
  const { seatIds } = z.object({ seatIds: z.array(z.number()).min(1).max(8) }).parse(req.body);
  await db.$transaction(async (tx) => {
    const seats = await tx.$queryRaw`SELECT * FROM seats WHERE id = ANY(${seatIds}) AND show_id = ${id} ORDER BY id FOR UPDATE`;
    if (seats.length !== seatIds.length || seats.some(s => s.status !== 'free')) throw new BookingError();
    const order = await tx.order.create({ data: { userId, showId: id, total: price * seats.length } });
    await tx.seat.updateMany({ where: { id: { in: seatIds } }, data: { status: 'booked', orderId: order.id } });
  });
});
```

## Hạn chế đã biết
- Toast hiện "180000 đ" chưa định dạng tiền.
- Gỡ ghế vẫn lẻ từng ghế, không hoàn đơn / không cập nhật `total` (Day 9 làm "Vé của tôi" + policy).
- Route `POST /seats/{seat}/booking` không còn được UI dùng (giữ lại vì có test).
- Giỏ chỉ ở trình duyệt: F5 là mất.

## Tự kiểm tra
1. Bỏ `order_by(Seat::id.asc())` → test nào fail? Vì sao lỗi (deadlock) khó bắt bằng test của project này?
2. Gửi `seat_ids: [1, 1]` → vì sao trả 422 mà DB không bị chạm?
3. Vì sao `total` lưu trong `orders` thay vì tính lại từ `shows.price`?
4. Đổi `price: i32` thành `f64` → rủi ro gì với tổng tiền?
5. `seats.len() != seat_ids.len()` bắt những trường hợp nào?
