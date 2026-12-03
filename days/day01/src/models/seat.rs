use laravel::model::model;
use laravel::time::Timestamp;

// Model (M). #[model] sinh sẵn query/find/create ≈ Prisma model. Bảng mặc định: `seats`.
#[model]
pub struct Seat {
    pub id: i64,
    pub label: String,
    pub row: String,
    pub number: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
