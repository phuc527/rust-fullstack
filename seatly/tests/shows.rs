use app::models::{SeatStatus, Show};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn home_lists_shows_with_free_seat_count(app: Application) -> laravel::Result<()> {
    let show = create!(Show {
        title: "Dune",
        starts_at: laravel::now()
    })
    .await?;
    create!(show.seats() { label: "A1", row: "A", number: 1 }).await?;
    create!(show.seats() { label: "A2", row: "A", number: 2, status: SeatStatus::Booked }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Shows/Index")
        .equals("shows.0.title", "Dune")
        .equals("shows.0.free_seats", 1);

    Ok(())
}

#[laravel::test]
async fn show_page_lists_only_its_own_seats(app: Application) -> laravel::Result<()> {
    let dune = create!(Show {
        title: "Dune",
        starts_at: laravel::now()
    })
    .await?;
    let other = create!(Show {
        title: "Other",
        starts_at: laravel::now()
    })
    .await?;
    create!(dune.seats() { label: "A1", row: "A", number: 1, status: SeatStatus::Held }).await?;
    create!(other.seats() { label: "B1", row: "B", number: 1 }).await?;

    app.get(format!("/shows/{}", dune.id))
        .await
        .assert_inertia()
        .component("Shows/Show")
        .equals("show.title", "Dune")
        .equals("seats.0.label", "A1")
        .equals("seats.0.status", "held")
        .missing("seats.1");

    Ok(())
}

#[laravel::test]
async fn missing_show_is_404(app: Application) {
    app.get("/shows/999").await.assert_not_found();
}
