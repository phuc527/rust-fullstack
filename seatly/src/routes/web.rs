use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{orders, registrations, seat_bookings, sessions, shows, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", shows::index);
    route.get("/shows/{show}", shows::show);
    route.get("/welcome", welcome::show);

    // Chỉ cho KHÁCH: đã đăng nhập mà vào /login → bị đưa về trang chủ.
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        // Throttle theo IP (khách): chặn 1 IP dò mật khẩu trên NHIỀU email / tạo tài khoản hàng loạt.
        // Bổ sung cho giới hạn theo email+IP trong sessions::store.
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(20).bucket("login"));
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
    });

    // Phải đăng nhập ≈ Express: app.use('/seats', requireAuth). Khách → redirect /login.
    route.middleware(Authenticate).group(|route| {
        route.post("/shows/{show}/orders", orders::store);
        route.post("/seats/{seat}/booking", seat_bookings::store);
        route.delete("/seats/{seat}/booking", seat_bookings::destroy);
        route.post("/logout", sessions::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
