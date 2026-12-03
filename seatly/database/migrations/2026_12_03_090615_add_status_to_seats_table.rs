use laravel::db::AnyTransaction;

// Sửa bảng có sẵn = migration MỚI (alter), không sửa file migration cũ đã chạy.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("seats", |table| {
            table.string("status").default("free");
        })
        .await
}
