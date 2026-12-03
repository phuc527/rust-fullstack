# Day 7 — Đăng ký / đăng nhập: validation, middleware, rate limit

**Kết quả:** header có "Đăng nhập / Đăng ký" (hoặc tên + "Đăng xuất"). Khách bấm ghế → bị đưa tới `/login`. Đăng nhập sai → báo lỗi ngay dưới ô email. Sai 5 lần/phút → bị chặn (429).

```sh
cd seatly
npm run dev
# Tài khoản mẫu (từ seeder): test@example.com / password
cargo test        # auth 8 + seats 8 + shows 3
```

## Routes
| Nhóm | Route | Handler |
|---|---|---|
| ai cũng vào | `GET /`, `GET /shows/{show}` | `shows::index`, `shows::show` |
| **chỉ khách** (`RedirectIfAuthenticated`) | `GET/POST /login`, `GET/POST /register` | `sessions::create/store`, `registrations::create/store` |
| **phải đăng nhập** (`Authenticate`) | `POST/DELETE /seats/{seat}/booking`, `POST /logout` | `seat_bookings::*`, `sessions::destroy` |

## Thay đổi so với Day 6
| File | Mới |
|---|---|
| `src/http/handlers/sessions.rs` | **mới**: `Login` input, `create` (`#[auth::page(login)]`), `store` (attempt + rate limit), `destroy` |
| `src/http/handlers/registrations.rs` | **mới**: `SignUp` input (`unique`, `confirmed`), `store` → `create!` + `auth.login` |
| `src/routes/web.rs` | 2 nhóm `route.middleware(...).group(...)` |
| `src/http/middleware/handle_inertia_requests.rs` | share `user: {id, name} \| null` cho mọi trang |
| `resources/js/layouts/AppLayout.tsx` | **mới**: header dùng chung |
| `resources/js/components/Field.tsx` | **mới**: label + input + lỗi (`aria-invalid`, `aria-describedby`) |
| `resources/js/pages/Auth/Login.tsx`, `Register.tsx` | **mới**: `<Form>` của Inertia |
| `tests/auth.rs` | **mới** 7 test; `tests/seats.rs` dùng `.acting_as(&user)` + test khách bị chặn |

## Khái niệm chốt hôm nay
- **`#[laravel::input]` + `#[validate(...)]`**: luật kiểm tra viết ngay trên field ≈ `z.object({ email: z.string().email() })`. Sai → tự redirect về form kèm `errors`, **handler không chạy**.
- **`Valid<T>` extractor**: handler nhận `T` **đã hợp lệ** → trong handler không cần `if (!email) …`.
- **Kiểu `Password`** thay `String`: không `Debug`/log ra được → mật khẩu không lọt vào log.
- **`#[transform(lowercase)]`**: chuẩn hóa email trước khi validate (`unique`) và đăng nhập.
- **Middleware nhóm route** ≈ `router.use(requireAuth)`. Chặn **trước** handler → handler đặt ghế không cần tự kiểm tra đăng nhập.
- **`rate_limit::check(...).await??`** — 2 dấu `?`:
  - `?` thứ nhất: lỗi hệ thống (cache hỏng) → 500
  - `?` thứ hai: vượt giới hạn → 429
  (giống `Result` lồng nhau ở Day 5)
- **2 lớp giới hạn**: `Throttle` middleware theo **IP** (20 lần/phút `/login`, 5 lần/phút `/register`) chặn 1 máy dò nhiều tài khoản / tạo tài khoản hàng loạt; còn `rate_limit` trong handler theo **email+IP** khóa riêng 1 tài khoản mà không khóa lây người khác cùng mạng.
- **`encrypt_history(true)`** + `clear_history()` khi đăng xuất: nút Back không hiện lại trang của người vừa đăng xuất (máy dùng chung).
- **Shared props** (`share`): dữ liệu gửi kèm mọi trang ≈ React Context toàn app.
- **Struct `SharedUser`**: chỉ gửi `id` + `name` xuống trình duyệt, không gửi cả `User` (email, hash mật khẩu đã `#[serde(skip)]`).
- **`Redirect::intended`**: quay lại trang GET khách định vào trước khi bị bắt đăng nhập.

## So với Express
```js
app.post('/login', loginLimiter, async (req, res) => {
  const { email, password } = loginSchema.parse(req.body);   // validate
  const user = await User.findOne({ email: email.toLowerCase() });
  if (!user || !(await bcrypt.compare(password, user.passwordHash))) return res.status(422)...
  req.session.userId = user.id;  req.session.regenerate(...)
  res.redirect(req.session.returnTo ?? '/');
});
app.use('/seats', requireAuth);
```

## Hạn chế đã biết
- Thông báo sai mật khẩu đang là tiếng Anh ("These credentials do not match our records.") — câu mặc định của framework.
- Khách bấm ghế → đăng nhập xong về **trang chủ**, không về lại suất đang xem (`intended` chỉ nhớ request GET; bấm ghế là POST).
- Chưa biết **ai** đặt ghế nào → ai cũng gỡ được ghế người khác. Day 9 thêm chủ vé + policy.

## Tự kiểm tra
1. Bỏ `#[transform(lowercase)]` ở `SignUp` → đăng ký `A@x.com` rồi đăng nhập `a@x.com` được không? Vì sao?
2. Sửa `password: Password` thành `password: String` → `create!` còn hash mật khẩu không? (gợi ý: thử, rồi xem bảng `users`)
3. Đổi `Limit::per_minute(5)` thành 2 → test nào fail?
4. Xóa `.acting_as(...)` ở 1 test đặt ghế → test báo gì?
5. Vì sao `SharedUser` không có field `email`?
