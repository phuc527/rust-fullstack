use laravel::db::AnyTransaction;

// Ghế trống thì chưa thuộc đơn nào → nullable. Xóa đơn → ghế trở về "không đơn" (null_on_delete).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("seats", |table| {
            table.foreign_id("order_id").nullable().constrained().null_on_delete();
        })
        .await
}
