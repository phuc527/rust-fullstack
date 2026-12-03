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
async fn seat_status_is_sent_as_lowercase_text(app: Application) -> laravel::Result<()> {
    create!(Seat { label: "C5", row: "C", number: 5, status: SeatStatus::Held }).await?;

    app.get("/seats").await.assert_inertia().equals("seats.0.status", "held");

    Ok(())
}
