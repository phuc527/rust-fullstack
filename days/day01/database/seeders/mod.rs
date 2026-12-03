use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Seat, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    seats().await
}

// Lưới 5 hàng × 10 ghế: A1..E10.
async fn seats() -> laravel::Result<()> {
    for row in 'A'..='E' {
        for number in 1..=10 {
            create!(Seat {
                label: format!("{row}{number}"),
                row: row.to_string(),
                number,
            })
            .await?;
        }
    }

    Ok(())
}
