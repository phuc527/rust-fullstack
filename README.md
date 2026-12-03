# Learn Rust — Seatly

Học Rust fullstack bằng cách xây **Seatly** (app đặt ghế rạp/sự kiện). Một project duy nhất, mỗi ngày nâng cấp thêm.

- **Framework:** Laravel for Rust (beta), mô hình MVC
- **Frontend:** Inertia + React/TS + Tailwind
- **DB:** Postgres chạy bằng Docker

Lộ trình chi tiết: [ROADMAP.md](ROADMAP.md)

## Cấu trúc
```
seatly/
  src/models/            Model (M)
  src/http/handlers/     Controller (C)
  resources/js/pages/    View (V) — trang React
  src/routes/web.rs      route
  database/migrations/   migration
  tests/                 feature test
  docs/dayXX.md          ← đọc trước: phần mới của từng ngày, so với Node, câu tự kiểm tra
```

## Chạy
```sh
docker start seatly-pg     # Postgres (tạo lần đầu: xem ROADMAP.md)
nvm use 26.13.1
cd seatly
laravel migrate
npm run dev                # BE + queue + Vite → http://127.0.0.1:8000
```

Test: `cd seatly && cargo test`

## Yêu cầu
- Rust ≥ 1.99, Node 26, Docker Desktop
- Laravel CLI: `powershell -ExecutionPolicy Bypass -c "irm https://laravel.com/install.ps1 | iex"`
