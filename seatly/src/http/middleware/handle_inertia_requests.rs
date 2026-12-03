use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use serde::Serialize;

use crate::models::User;

pub struct HandleInertiaRequests;

// Chỉ gửi id + tên xuống trình duyệt, không gửi cả model User (email, ...).
#[derive(Serialize)]
struct SharedUser {
    id: u64,
    name: String,
}

impl inertia::Middleware for HandleInertiaRequests {
    // Props gửi kèm MỌI trang ≈ React context toàn app. Header đọc `auth.user` để hiện tên / nút đăng nhập.
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user => user.map(|user| SharedUser { id: user.id, name: user.name }),
        })
    }

    // Mã hóa history của trình duyệt → sau khi đăng xuất (clear_history), nút Back
    // không hiện lại trang của người vừa đăng xuất (quan trọng trên máy dùng chung).
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
