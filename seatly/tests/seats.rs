use app::models::{BookingError, Seat, SeatStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn cancelling_a_booked_seat_frees_it(app: Application) -> laravel::Result<()> {
    let seat = create!(Seat {
        label: "A1",
        row: "A",
        number: 1,
        status: SeatStatus::Booked
    })
    .await?;

    app.delete(format!("/seats/{}/booking", seat.id))
        .await
        .assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Free);
    Ok(())
}

#[laravel::test]
async fn cancelling_a_free_seat_changes_nothing(app: Application) -> laravel::Result<()> {
    let seat = create!(Seat {
        label: "A1",
        row: "A",
        number: 1
    })
    .await?;

    app.delete(format!("/seats/{}/booking", seat.id))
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
    let seat = create!(Seat {
        label: "A1",
        row: "A",
        number: 1
    })
    .await?;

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
    let held = create!(Seat {
        label: "C5",
        row: "C",
        number: 5,
        status: SeatStatus::Held
    })
    .await?;

    assert_eq!(held.check_bookable(), Err(BookingError::Held("C5".into())));
    assert_eq!(
        held.check_bookable().unwrap_err().to_string(),
        "Ghế C5 đang có người giữ"
    );
    assert_eq!(held.check_cancellable(), Err(BookingError::NotBooked("C5".into())));
    Ok(())
}

#[laravel::test]
async fn seats_page_lists_seats(app: Application) -> laravel::Result<()> {
    create!(Seat {
        label: "A1",
        row: "A",
        number: 1
    })
    .await?;

    app.get("/seats")
        .await
        .assert_inertia()
        .component("Seats/Index")
        .equals("seats.0.label", "A1")
        .equals("seats.0.status", "free");

    Ok(())
}

#[laravel::test]
async fn booking_a_free_seat_marks_it_booked(app: Application) -> laravel::Result<()> {
    let seat = create!(Seat {
        label: "A1",
        row: "A",
        number: 1
    })
    .await?;

    app.post(format!("/seats/{}/booking", seat.id)).await.assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Booked);
    Ok(())
}

#[laravel::test]
async fn booking_a_held_seat_leaves_it_held(app: Application) -> laravel::Result<()> {
    let seat = create!(Seat {
        label: "C5",
        row: "C",
        number: 5,
        status: SeatStatus::Held
    })
    .await?;

    app.post(format!("/seats/{}/booking", seat.id)).await.assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Held);
    Ok(())
}

#[laravel::test]
async fn booking_a_missing_seat_is_404(app: Application) {
    app.post("/seats/999/booking").await.assert_not_found();
}

#[laravel::test]
async fn seat_status_is_sent_as_lowercase_text(app: Application) -> laravel::Result<()> {
    create!(Seat {
        label: "C5",
        row: "C",
        number: 5,
        status: SeatStatus::Held
    })
    .await?;

    app.get("/seats")
        .await
        .assert_inertia()
        .equals("seats.0.status", "held");

    Ok(())
}
