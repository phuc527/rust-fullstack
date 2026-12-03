use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shows", |table| {
            table.id();
            table.string("title");
            table.timestamp("starts_at");
            table.timestamps();
        })
        .await
}
