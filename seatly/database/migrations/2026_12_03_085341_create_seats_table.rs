use laravel::db::AnyTransaction;

// Chỉ có chiều "lên", không có down: muốn hoàn tác thì viết migration mới.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("seats", |table| {
            table.id();
            table.string("label").unique();
            table.string("row").length(1);
            table.integer("number");
            table.timestamps();
        })
        .await
}
