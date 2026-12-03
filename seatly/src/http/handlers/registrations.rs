use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::shows;
use crate::models::User;

// #[laravel::input] + #[validate(...)]: khai báo luật kiểm tra ngay trên struct ≈ schema zod.
// Sai → tự redirect về form kèm lỗi từng field, handler không chạy.
#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    // `confirmed`: phải có field `password_confirmation` trùng khớp.
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<SignUp>) -> laravel::Result<Redirect> {
    // create! tự hash mật khẩu (bcrypt) → DB không bao giờ chứa mật khẩu thô.
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(shows::index))
}
