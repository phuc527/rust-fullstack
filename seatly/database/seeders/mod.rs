use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Seat, SeatStatus, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    seats().await
}

// Lưới 5 hàng × 10 ghế: A1..E10. C5, C6 đang có người giữ để thấy màu.
async fn seats() -> laravel::Result<()> {
    for row in 'A'..='E' {
        for number in 1..=10 {
            create!(Seat {
                label: format!("{row}{number}"),
                row: row.to_string(),
                number,
                status: initial_status(row, number),
            })
            .await?;
        }
    }

    Ok(())
}

fn initial_status(row: char, number: i32) -> SeatStatus {
    match (row, number) {
        ('C', 5 | 6) => SeatStatus::Held,
        _ => SeatStatus::Free,
    }
}
