use laravel::db::{self, AnyTransaction};

// Ghế giờ thuộc 1 suất chiếu. Cột show_id NOT NULL không thể thêm vào bảng đang có dữ liệu
// mà không biết gán suất nào → xóa ghế cũ (chỉ là dữ liệu seed), rồi `laravel migrate:fresh --seed`.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    db::query!(tx, "DELETE FROM seats").delete().await?;

    tx.schema()
        .alter("seats", |table| {
            table.foreign_id("show_id").constrained().cascade_on_delete();
            // "A1" giờ chỉ duy nhất TRONG 1 suất (mỗi suất đều có A1).
            table.drop_unique(["label"]);
            table.unique(["show_id", "label"]);
        })
        .await
}
