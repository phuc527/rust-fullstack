use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{SeatStatus, Show, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let now = laravel::now();
    // Mảng tuple (tên, giờ chiếu); `for (a, b) in [...]` destructure từng phần tử.
    for (title, starts_at) in [
        ("Dune: Phần Ba", now.plus(2.hours())),
        ("Lật Mặt 8", now.plus(1.day())),
        ("Inside Out 3", now.plus(2.days())),
    ] {
        let show = create!(Show { title, starts_at }).await?;
        seats(&show).await?;
    }

    Ok(())
}

// Lưới 5 hàng × 10 ghế: A1..E10. C5, C6 đang có người giữ để thấy màu.
// `create!(show.seats() {...})`: tạo ghế qua quan hệ → framework tự điền show_id.
async fn seats(show: &Show) -> laravel::Result<()> {
    for row in 'A'..='E' {
        for number in 1..=10 {
            create!(show.seats() {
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
