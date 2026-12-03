# Day 2 — Trạng thái ghế: `enum`, `match`, cột enum

**Kết quả:** ghế có 3 trạng thái **Trống / Đang giữ / Đã đặt**, mỗi trạng thái một màu, có chú thích màu phía trên. C5, C6 đang giữ (cam).

```sh
cd seatly
laravel migrate                 # chạy migration mới (thêm cột status)
laravel migrate:fresh --seed    # hoặc: xóa sạch DB dev + seed lại để thấy C5, C6 màu cam
npm run dev
```

## Thay đổi so với Day 1
| File | Mới |
|---|---|
| `database/migrations/..._add_status_to_seats_table.rs` | **mới**: `alter("seats")` thêm cột `status` text, default `'free'` |
| `src/models/seat.rs` | `enum SeatStatus { Free, Held, Booked }` + field `#[default] status` |
| `database/seeders/mod.rs` | `initial_status(row, number)` dùng `match` tuple: C5, C6 → `Held` |
| `resources/js/pages/Seats/Index.tsx` | type `SeatStatus`, bảng `STATUS` (nhãn + màu), chú thích màu |
| `tests/seats.rs` | kiểm `status` gửi xuống là `"free"` / `"held"` |

## Khái niệm chốt hôm nay
- **`enum`** ≈ TS union `'free' | 'held' | 'booked'`. Rust chặn giá trị lạ ngay khi đọc từ DB: cột chứa `"sold"` thì query báo lỗi, không lọt vào UI.
- **`match` phải đủ case**: thêm `SeatStatus::Sold` thì mọi `match` thiếu case đều lỗi compile. Bên TS, `Record<SeatStatus, …>` cho hiệu ứng tương tự.
- **Pattern** `('C', 5 | 6)`: match tuple; `|` là "hoặc"; `_` là mọi trường hợp còn lại.
- **`#[derive(Enum)]` + `#[serde(rename_all = "snake_case")]`**: `Held` lưu xuống DB và gửi cho React đều là `"held"`.
- **`#[default]`** trên field: cột có default ở DB nên `create!` được phép bỏ qua (test Day 1 vẫn chạy không cần sửa).
- **`Copy`**: enum nhỏ, gán là copy chứ không move.
- **Migration forward-only**: muốn sửa bảng thì viết migration **mới** (`alter`), không sửa file migration đã chạy.

## So với TS
```ts
type SeatStatus = 'free' | 'held' | 'booked';
function initialStatus(row: string, n: number): SeatStatus {
  return row === 'C' && (n === 5 || n === 6) ? 'held' : 'free';
}
// DB trả 'sold' → TS vẫn nhận vào runtime, không ai báo.
```

## Tự kiểm tra
1. Thêm `Sold` vào `SeatStatus` thì `cargo build` lỗi ở đâu? Còn `npm run types:check`?
2. Bỏ `#[default]` trên `status` → test nào lỗi compile? Vì sao?
3. Trong Postgres: `UPDATE seats SET status='sold' WHERE label='A1';` rồi mở trang → thấy gì?
4. Đổi `('C', 5 | 6)` thành `('C', 5..=7)` → ghế nào cam?
5. `cargo test seats` (2 test), `npm run types:check`.
