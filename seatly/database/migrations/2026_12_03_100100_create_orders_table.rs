use laravel::db::AnyTransaction;

// 1 đơn = 1 lần bấm "Đặt": của 1 người, cho 1 suất, gồm nhiều ghế (seats.order_id trỏ về đây).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("show_id").constrained().cascade_on_delete();
            // Tổng tiền CHỐT lúc đặt: suất đổi giá sau đó, đơn cũ vẫn giữ giá cũ.
            table.integer("total");
            table.timestamps();
        })
        .await
}
