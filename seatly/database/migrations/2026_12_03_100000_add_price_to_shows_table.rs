use laravel::db::AnyTransaction;

// Giá vé theo suất (VND, số nguyên: tiền KHÔNG dùng float vì 0.1 + 0.2 != 0.3).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shows", |table| {
            table.integer("price").default(90_000);
        })
        .await
}
