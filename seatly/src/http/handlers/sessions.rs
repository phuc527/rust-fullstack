use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::http::handlers::shows;
use crate::models::User;

// "Phiên đăng nhập" là 1 resource: create = form, store = đăng nhập, destroy = đăng xuất.
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    // `Password` thay vì String: không bao giờ bị in ra log.
    #[validate(required)]
    password: Password,
}

// Đánh dấu đây là trang login → middleware Authenticate biết redirect khách về đâu.
#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

// Sai 5 lần/phút (theo email + IP) → bị chặn tạm thời, chống dò mật khẩu.
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth.attempt(&login.email, &login.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    // Quay lại trang khách định vào trước khi bị bắt đăng nhập; không có thì về trang chủ.
    Ok(Redirect::intended(shows::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
