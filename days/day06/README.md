# Day 6 — Crate `shared`: một model cho cả api và web

**Kết quả:** UI y như Day 5, nhưng `Seat`, `SeatStatus` và `ApiError` chỉ còn định nghĩa **1 lần** trong `shared/`. Đổi 1 field là api và web cùng lỗi compile, nên không thể lệch nhau.

```sh
cd days/day06
docker compose up --build
```

## Cấu trúc
```
day06/
  shared/          crate lib: Seat, SeatStatus, ApiError + book()/cancel()/grid() + test
  api/  Cargo.toml   shared = { path = "../shared" }
  web/  Cargo.toml   shared = { path = "../shared" }
  docker-compose.yml   build context = day06/ (để Docker thấy shared/)
  .dockerignore        **/target, **/dist
```

## Thay đổi so với Day 5
| File | Mới |
|---|---|
| `shared/` | **mới**. Gom model + logic đặt/gỡ ghế + 4 unit test (thêm `json_round_trip`) |
| `api/src/models/seat.rs` | **xóa**, đã chuyển sang shared |
| `api/src/models/mod.rs`, `web/src/models.rs` | `pub use shared::{...}`: code cũ vẫn `use crate::models::Seat` |
| `api/src/error.rs` | bỏ `ErrorBody` riêng, dùng `shared::ApiError` |
| `web/src/models.rs` | `trait StatusView` cho `class()` / `label()` |
| `*/Dockerfile`, `docker-compose.yml` | context lên `day06/`, `COPY shared /shared` |

## Khái niệm chốt hôm nay
- **Crate** ≈ 1 package npm. `path = "../shared"` giống `"@seatly/shared": "workspace:*"`.
- **Cùng code, 2 target**: shared chỉ phụ thuộc serde nên compile được cả native (api) lẫn wasm (web).
- **Orphan rule**: chỉ crate định nghĩa `SeatStatus` mới được viết `impl SeatStatus { fn class() }`. Web là crate khác nên phải định nghĩa **trait riêng** (`StatusView`) rồi `impl StatusView for SeatStatus`.
- **Trait phải được `use` mới gọi được method.** Bỏ `StatusView` khỏi `use` trong `seat_grid.rs` thì `.class()` báo lỗi "method not found".
- **`pub use`** = re-export (≈ `export { Seat } from '@seatly/shared'`).
- **Logic UI ở web, logic nghiệp vụ ở shared**: màu và nhãn là chuyện của UI nên không đưa vào shared.

## So với TS monorepo
```ts
// packages/shared/index.ts
export type Seat = { id: string; status: 'free' | 'held' | 'booked' };
// TS: type chỉ tồn tại lúc compile → server gửi sai JSON thì web vẫn nhận.
// Rust: serde sinh code parse từ CHÍNH struct đó → sai là Err ngay.
```

## Tự kiểm tra
1. Đổi `pub col: u8` thành `pub seat_no: u8` trong shared. `cargo build` ở api và web báo lỗi ở đâu?
2. Thử viết `impl SeatStatus { fn foo(self) {} }` trong `web/src/models.rs` thì lỗi mã nào? (gợi ý: E0116)
3. Bỏ `StatusView` khỏi `use` trong `seat_grid.rs` thì compiler gợi ý gì?
4. Vì sao Dockerfile phải `COPY shared /shared` chứ không phải `/app/shared`? (gợi ý: `../shared` tính từ `/app`)
5. `cd shared && cargo test` (4), `cd api && cargo test` (3 integration), `cd web && cargo test --test models` (3).
