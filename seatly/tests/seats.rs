use app::models::{Seat, SeatStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn seats_page_lists_seats(app: Application) -> laravel::Result<()> {
    create!(Seat { label: "A1", row: "A", number: 1 }).await?;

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
    let seat = create!(Seat { label: "A1", row: "A", number: 1 }).await?;

    app.post(format!("/seats/{}/booking", seat.id)).await.assert_redirect();

    assert_eq!(Seat::find_or_fail(seat.id).await?.status, SeatStatus::Booked);
    Ok(())
}

#[laravel::test]
async fn booking_a_held_seat_leaves_it_held(app: Application) -> laravel::Result<()> {
    let seat = create!(Seat { label: "C5", row: "C", number: 5, status: SeatStatus::Held }).await?;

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
    create!(Seat { label: "C5", row: "C", number: 5, status: SeatStatus::Held }).await?;

    app.get("/seats").await.assert_inertia().equals("seats.0.status", "held");

    Ok(())
}
