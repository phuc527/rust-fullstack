use app::models::{Order, Seat, SeatStatus, Show, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

// Suất giá 100.000 + n ghế A1..An, ghế `held` chỉ định riêng.
async fn show_with_seats(n: i32, held: &[i32]) -> laravel::Result<(Show, Vec<Seat>)> {
    let show = create!(Show {
        title: "Test",
        starts_at: laravel::now(),
        price: 100_000
    })
    .await?;

    let mut seats = Vec::new();
    for number in 1..=n {
        let status = if held.contains(&number) {
            SeatStatus::Held
        } else {
            SeatStatus::Free
        };
        seats.push(create!(show.seats() { label: format!("A{number}"), row: "A", number, status }).await?);
    }
    Ok((show, seats))
}

async fn status(seat: &Seat) -> laravel::Result<SeatStatus> {
    Ok(Seat::find_or_fail(seat.id).await?.status)
}

#[laravel::test]
async fn ordering_books_all_seats_and_computes_total(app: Application) -> laravel::Result<()> {
    let (show, seats) = show_with_seats(3, &[]).await?;
    let user = User::factory().create().await?;

    app.post(format!("/shows/{}/orders", show.id))
        .acting_as(&user)
        .json(json!({ "seat_ids": [seats[0].id, seats[1].id] }))
        .await
        .assert_redirect();

    let order = Order::query().first_or_fail().await?;
    assert_eq!(order.total, 200_000); // 2 ghế × 100.000, tính ở server
    assert_eq!(status(&seats[0]).await?, SeatStatus::Booked);
    assert_eq!(status(&seats[1]).await?, SeatStatus::Booked);
    assert_eq!(status(&seats[2]).await?, SeatStatus::Free);
    Ok(())
}

// Tất cả hoặc không: 1 ghế bận → rollback, ghế còn lại KHÔNG bị đặt, không có đơn.
#[laravel::test]
async fn one_unavailable_seat_rolls_back_the_whole_order(app: Application) -> laravel::Result<()> {
    let (show, seats) = show_with_seats(2, &[2]).await?;

    app.post(format!("/shows/{}/orders", show.id))
        .acting_as(&User::factory().create().await?)
        .json(json!({ "seat_ids": [seats[0].id, seats[1].id] }))
        .await
        .assert_redirect();

    assert_eq!(status(&seats[0]).await?, SeatStatus::Free);
    assert_eq!(Order::query().get().await?.len(), 0);
    Ok(())
}

#[laravel::test]
async fn seats_from_another_show_are_rejected(app: Application) -> laravel::Result<()> {
    let (show, _) = show_with_seats(1, &[]).await?;
    let (_, other) = show_with_seats(1, &[]).await?;

    app.post(format!("/shows/{}/orders", show.id))
        .acting_as(&User::factory().create().await?)
        .json(json!({ "seat_ids": [other[0].id] }))
        .await
        .assert_redirect();

    assert_eq!(status(&other[0]).await?, SeatStatus::Free);
    Ok(())
}

#[laravel::test]
async fn invalid_carts_are_rejected_before_the_handler(app: Application) -> laravel::Result<()> {
    let (show, seats) = show_with_seats(1, &[]).await?;
    let user = User::factory().create().await?;
    let id = seats[0].id;
    let nine: Vec<i64> = (1..=9).collect();

    for body in [
        json!({ "seat_ids": [] }),
        json!({ "seat_ids": [id, id] }),
        json!({ "seat_ids": nine }),
    ] {
        app.post(format!("/shows/{}/orders", show.id))
            .acting_as(&user)
            .json(body)
            .await
            .assert_status(422); // JSON request → 422 (trình duyệt/Inertia thì được redirect back kèm lỗi)
    }

    assert_eq!(status(&seats[0]).await?, SeatStatus::Free);
    assert_eq!(Order::query().get().await?.len(), 0);
    Ok(())
}

#[laravel::test]
async fn guests_cannot_order(app: Application) -> laravel::Result<()> {
    let (show, seats) = show_with_seats(1, &[]).await?;

    app.post(format!("/shows/{}/orders", show.id))
        .json(json!({ "seat_ids": [seats[0].id] }))
        .await
        .assert_status(401); // JSON request → 401 (trình duyệt thì redirect /login)

    assert_eq!(status(&seats[0]).await?, SeatStatus::Free);
    Ok(())
}
