use app::models::{BookingError, Seat, SeatStatus, Show, User};
use laravel::model::create;
use laravel::testing::prelude::*;

// Ghế bắt buộc thuộc 1 suất → helper tạo suất rồi tạo ghế qua quan hệ `show.seats()`.
async fn seat(label: &str, status: SeatStatus) -> laravel::Result<Seat> {
    let show = create!(Show {
        title: "Test",
        starts_at: laravel::now()
    })
    .await?;

    create!(show.seats() {
        label,
        row: &label[..1],
        number: 1,
        status
    })
    .await
}

#[laravel::test]
async fn booking_a_free_seat_marks_it_booked(app: Application) -> laravel::Result<()> {
    let seat = seat("A1", SeatStatus::Free).await?;

    app.post(format!("/seats/{}/booking", seat.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Booked);
    Ok(())
}

#[laravel::test]
async fn booking_a_held_seat_leaves_it_held(app: Application) -> laravel::Result<()> {
    let seat = seat("C5", SeatStatus::Held).await?;

    app.post(format!("/seats/{}/booking", seat.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Held);
    Ok(())
}

#[laravel::test]
async fn booking_a_missing_seat_is_404(app: Application) -> laravel::Result<()> {
    app.post("/seats/999/booking")
        .acting_as(&User::factory().create().await?)
        .await
        .assert_not_found();
    Ok(())
}

// Khách chưa đăng nhập → middleware Authenticate chặn TRƯỚC handler, ghế không đổi.
#[laravel::test]
async fn guests_are_sent_to_login_and_seat_stays_free(app: Application) -> laravel::Result<()> {
    let seat = seat("A1", SeatStatus::Free).await?;

    app.post(format!("/seats/{}/booking", seat.id))
        .await
        .assert_redirect_to("/login");

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Free);
    Ok(())
}

#[laravel::test]
async fn cancelling_a_booked_seat_frees_it(app: Application) -> laravel::Result<()> {
    let seat = seat("A1", SeatStatus::Booked).await?;

    app.delete(format!("/seats/{}/booking", seat.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Free);
    Ok(())
}

#[laravel::test]
async fn cancelling_a_free_seat_changes_nothing(app: Application) -> laravel::Result<()> {
    let seat = seat("A1", SeatStatus::Free).await?;

    app.delete(format!("/seats/{}/booking", seat.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Free);
    Ok(())
}

// Lượt đặt thứ 2 phải đọc lại trạng thái MỚI trong transaction và bị từ chối.
// Lưu ý: test chạy trên 1 kết nối DB nên KHÔNG chứng minh được khóa hàng chống race thật;
// phần đó kiểm bằng tay (xem docs/day05.md).
#[laravel::test]
async fn second_booking_of_same_seat_is_rejected(_app: Application) -> laravel::Result<()> {
    let seat = seat("A1", SeatStatus::Free).await?;

    assert!(Seat::book(seat.id).await?.is_ok());
    assert_eq!(
        Seat::book(seat.id).await?.err(),
        Some(BookingError::AlreadyBooked("A1".into()))
    );
    Ok(())
}

// Test thẳng logic của model, không qua HTTP ≈ unit test hàm thuần.
#[laravel::test]
async fn booking_errors_explain_why(_app: Application) -> laravel::Result<()> {
    let held = seat("C5", SeatStatus::Held).await?;

    assert_eq!(held.check_bookable(), Err(BookingError::Held("C5".into())));
    assert_eq!(
        held.check_bookable().unwrap_err().to_string(),
        "Ghế C5 đang có người giữ"
    );
    assert_eq!(held.check_cancellable(), Err(BookingError::NotBooked("C5".into())));
    Ok(())
}
