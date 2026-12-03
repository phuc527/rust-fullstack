use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Phúc"),
            ("email", "Phuc@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    // #[transform(lowercase)] → email lưu chữ thường.
    let user = User::query()
        .filter(User::email.eq("phuc@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(user.name, "Phúc");
    Ok(())
}

#[laravel::test]
async fn register_rejects_mismatched_password(app: Application) {
    app.post("/register")
        .form([
            ("name", "Phúc"),
            ("email", "phuc@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "khac-hoan-toan"),
        ])
        .await
        .assert_redirect()
        .assert_guest();
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn wrong_password_stays_guest(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "sai-roi")])
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

// Sai 5 lần → lần 6 bị chặn dù ĐÚNG mật khẩu (chống dò mật khẩu).
#[laravel::test]
async fn login_is_throttled_after_five_failures(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "sai-roi")])
            .await
            .assert_guest();
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

// Khóa theo email+IP: 1 tài khoản bị khóa KHÔNG được khóa lây người khác cùng IP (NAT công ty),
// và đổi hoa/thường email không lách được giới hạn.
#[laravel::test]
async fn throttle_is_per_account_and_case_insensitive(app: Application) -> laravel::Result<()> {
    let victim = create!(User::factory() { email: "victim@example.com", password: "password" }).await?;
    let other = create!(User::factory() { password: "password" }).await?;

    for email in [
        "victim@example.com",
        "VICTIM@example.com",
        "Victim@Example.com",
        "victim@EXAMPLE.com",
        "VICTIM@EXAMPLE.COM",
    ] {
        app.post("/login")
            .form([("email", email), ("password", "sai-roi")])
            .await;
    }

    app.post("/login")
        .form([("email", victim.email.as_str()), ("password", "password")])
        .await
        .assert_status(429);

    app.post("/login")
        .form([("email", other.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&other);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}
