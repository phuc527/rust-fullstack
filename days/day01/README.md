# Day 1 — Laravel for Rust: MVC, migration, model, lưới ghế

**Kết quả:** `http://127.0.0.1:8000/seats` hiện lưới 5×10 ghế (A1 → E10) lấy từ Postgres.

```sh
cd days/day01
cp .env.example .env    # sửa DATABASE_URL=postgres://postgres:postgres@127.0.0.1/laravel
laravel key:generate    # lần đầu
laravel migrate
laravel db:seed
laravel dev             # app + queue + Vite, cổng 8000
```

## MVC trong Laravel for Rust
| Phần | File | ≈ Node/React |
|---|---|---|
| **Model** | `src/models/seat.rs` (`#[model] struct Seat`) | Prisma model |
| **View** | `resources/js/pages/Seats/Index.tsx` | React component |
| **Controller** | `src/http/handlers/seats.rs` (`index`) | Express route handler |
| Route | `src/routes/web.rs`: `route.get("/seats", seats::index)` | `app.get('/seats', ...)` |
| Migration | `database/migrations/..._create_seats_table.rs` | knex/prisma migrate |
| Seeder | `database/seeders/mod.rs` | `prisma db seed` |

**Inertia** là chất keo giữa C và V: handler gọi `inertia::render("Seats/Index", props! { seats })`, Rust gửi `seats` dạng JSON, React nhận qua props. Không cần tự viết API rồi `fetch`.

## Khái niệm chốt hôm nay
- **`#[model]`**: macro sinh sẵn `query()`, `find()`, `create()`… từ struct. Tên bảng mặc định là `seats` (snake_case, số nhiều).
- **Migration chỉ có chiều lên**: không có `down`. Muốn sửa thì viết migration mới.
- **`async fn` + `.await`**: giống JS, nhưng future chỉ chạy khi được `.await`.
- **`?`**: lỗi DB thì return `Err` ngay, framework biến nó thành 500. Không cần try/catch.
- **`laravel::Result<T>`**: kiểu trả về có thể lỗi, giống `Promise<T>` có thể reject, nhưng lỗi nằm trong kiểu.
- **Range ký tự `'A'..='E'`**: `..=` là bao gồm cả cận trên.
- **`create!(Seat { ... })`**: bỏ qua `id`/`created_at`, framework tự điền.

## Test
`tests/seats.rs`: tạo 1 ghế, `GET /seats`, rồi kiểm component `Seats/Index` và `seats.0.label == "A1"`. Mỗi test chạy trên DB sạch.
```sh
cargo test seats
```

## Tự kiểm tra
1. `laravel route:list` → thấy `/seats` trỏ tới handler nào?
2. Đổi `pub number: i32` thành `pub number: String` → `cargo build` có lỗi không? Chạy trang thì sao?
3. Bỏ `.await` sau `.get()` trong handler → compiler nói gì?
4. Chạy `laravel db:seed` lần 2 → lỗi gì? Vì sao? (gợi ý: `label` unique)
5. Thêm `.order_by(Seat::number.desc())` → thứ tự đổi thế nào?
