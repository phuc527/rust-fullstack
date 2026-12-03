# Day 6 — Suất chiếu: quan hệ 1-n, khóa ngoại, `into_iter().map().collect()`

**Kết quả:** trang chủ là danh sách suất chiếu (tên, giờ, "Còn X ghế"). Bấm vào 1 suất → sơ đồ ghế **của riêng suất đó**. Đặt ghế xong quay lại → số ghế trống giảm.

```sh
cd seatly
laravel migrate:fresh --seed   # BẮT BUỘC: ghế cũ không có show_id (xem migration)
npm run dev
cargo test                     # seats 7 + shows 3
```

## Mô hình dữ liệu
```
shows (id, title, starts_at)
  └── 1 ─── n ── seats (id, show_id → shows.id, label, row, number, status)
                 unique (show_id, label)   ← mỗi suất đều có A1, nhưng 1 suất chỉ 1 A1
```

## Routes
| Method | URL | Handler | Trang |
|---|---|---|---|
| GET | `/` | `shows::index` | `Shows/Index` |
| GET | `/shows/{show}` | `shows::show` | `Shows/Show` |
| POST/DELETE | `/seats/{seat}/booking` | `seat_bookings::store/destroy` | (redirect back) |

## Thay đổi so với Day 5
| File | Mới |
|---|---|
| `database/migrations/..._create_shows_table.rs` | **mới**: bảng `shows` |
| `database/migrations/..._add_show_id_to_seats_table.rs` | **mới**: `foreign_id("show_id").constrained().cascade_on_delete()`, unique `(show_id, label)` |
| `src/models/show.rs` | **mới**: `Show` + `#[has_many] seats: HasMany<Seat>` |
| `src/models/seat.rs` | + `show_id: i64` |
| `src/http/handlers/shows.rs` | **mới** (thay `seats.rs`): `index` (đếm ghế trống), `show` |
| `database/seeders/mod.rs` | 3 suất, mỗi suất 50 ghế tạo qua `show.seats()` |
| `resources/js/pages/Shows/Index.tsx`, `Show.tsx` | **mới** (thay `Seats/Index.tsx`) |
| `tests/shows.rs` | **mới**; `tests/seats.rs` dùng helper `seat()` tạo suất trước |

## Khái niệm chốt hôm nay
- **`#[has_many]`**: `show.seats()` trả query **đã lọc sẵn** `WHERE show_id = ?` ≈ Prisma `prisma.show.findUnique(...).seats()`.
- **Khóa ngoại** `constrained().cascade_on_delete()`: DB tự chặn ghế trỏ tới suất không tồn tại; xóa suất → xóa luôn ghế.
- **`with_count(...)`**: đếm quan hệ ngay trong 1 query (không N+1). Có lọc: chỉ đếm ghế `Free`.
- **DTO `ShowCard`** (`#[derive(Serialize)]`): chỉ gửi xuống những field UI cần.
- **`into_iter()` vs `iter()`**:
  - `iter()` mượn từng phần tử (`&Show`) → muốn lấy `title` phải `.clone()`
  - `into_iter()` **lấy quyền sở hữu** (`Show`) → **move** `title` sang `ShowCard`, không copy. Sau đó `shows` cũ không dùng được nữa.
- **`.collect()`** gom iterator thành `Vec<ShowCard>`; kiểu đích ghi ở `let shows: Vec<ShowCard>`.
- **Destructure tuple trong `for`**: `for (title, starts_at) in [...]`.
- **`&label[..1]`**: slice chuỗi lấy ký tự đầu (byte!) — an toàn vì "A".."E" là ASCII.
- **Trait phải được import**: thiếu `use laravel::prelude::*` thì `Show::seats.query(...)` báo "method not found… trait not in scope".

## So với Node/Prisma
```ts
const shows = await prisma.show.findMany({
  orderBy: { startsAt: 'asc' },
  include: { _count: { select: { seats: { where: { status: 'free' } } } } },
});
const cards = shows.map(s => ({ id: s.id, title: s.title, startsAt: s.startsAt, freeSeats: s._count.seats }));
```

## Tự kiểm tra
1. Đổi `shows.into_iter()` thành `shows.iter()` → lỗi gì ở `title: show.title`? Sửa thế nào?
2. Bỏ `.missing("seats.1")` trong `show_page_lists_only_its_own_seats` → test còn bắt được lỗi "trang hiện ghế của suất khác" không?
3. `DELETE FROM shows WHERE id=1;` trong psql → ghế của suất 1 thế nào? Vì sao?
4. Tạo 2 ghế `A1` cùng suất → lỗi gì? Khác suất thì sao?
5. Vì sao migration phải `DELETE FROM seats` trước khi thêm `show_id`?
