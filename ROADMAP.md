# Seatly — học Rust fullstack với Laravel for Rust (beta)

Một project duy nhất `seatly/`, mỗi ngày nâng cấp code trên chính nó. Ghi chú từng ngày ở `seatly/docs/dayXX.md`.
Cách học: đọc `docs/dayXX.md` → xem diff/code → `npm run dev` → trả lời "Tự kiểm tra".

Stack: **Laravel for Rust** (MVC: model · handler · Inertia page) · **Inertia + React/TS + Tailwind** · **Postgres (Docker)**

Chuẩn bị 1 lần:
```sh
docker run -d --name seatly-pg -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=laravel -p 5432:5432 -v seatly-pg:/var/lib/postgresql/data postgres:17
nvm use 26.13.1   # Node LTS mới
```

| Day | Backend (Rust) | Frontend (Inertia React) | Khái niệm chính | Level |
|---|---|---|---|---|
| 1 ✅ | Migration `seats`, model `Seat`, seeder 5×10, `GET /seats` | Trang lưới ghế | MVC, `#[model]`, migration, seeder, `async`/`?` | ⭐ |
| 2 ✅ | `enum SeatStatus` (cột enum) | Màu theo trạng thái + chú thích | enum, `match`, serde | ⭐⭐ |
| 3 ✅ | `POST /seats/{seat}/booking` (sub-resource), route model binding | Click ghế → đặt (`router.post`) | ownership, borrow, `Result` | ⭐⭐ |
| 4 ✅ | Gỡ đặt (`DELETE`), lỗi 409/404 qua `abort` | Flash lỗi | error handling, `?`, trait | ⭐⭐ |
| 5 ✅ | Transaction + khóa hàng chống đặt trùng | Optimistic UI + rollback | transaction, concurrency | ⭐⭐⭐ |
| 6 ✅ | Model `Show` (suất chiếu) 1-n `Seat` | Danh sách suất → sơ đồ ghế | relationships, generics | ⭐⭐⭐ |
| 7 ✅ | Đăng ký / đăng nhập (auth có sẵn) | Form login | `Authenticated<User>`, policy | ⭐⭐⭐ |
| 8 ✅ | Validation `Valid<T>`, đặt nhiều ghế 1 order | Giỏ ghế, tổng tiền | `#[laravel::input]`, collections | ⭐⭐⭐ |
| 9 | "Vé của tôi" + policy chỉ chủ vé được gỡ | Trang vé của tôi | authorization, traits | ⭐⭐⭐ |
| 10 | Hold ghế 5 phút + queued job nhả ghế | Đồng hồ đếm ngược | queues, scheduling | ⭐⭐⭐⭐ |
| 11 | Broadcasting: ghế realtime | Ghế cập nhật giữa các tab | events, channels | ⭐⭐⭐⭐ |
| 12 | Rate limiting, tracing, mail xác nhận vé | — | middleware, mail | ⭐⭐⭐⭐ |
| 13 | Feature test + factories đầy đủ | — | testing | ⭐⭐⭐ |
| 14 | Admin: tạo suất chiếu, phân quyền | Trang admin | enum role, gates | ⭐⭐⭐⭐ |
| 15 | Build production + Docker image | SSR (`INERTIA_SSR`) | deploy | ⭐⭐⭐⭐ |

Mỗi ngày nhắn **"ngày kế"** → nâng cấp `seatly/` + thêm `docs/dayXX.md` giải thích phần mới.
