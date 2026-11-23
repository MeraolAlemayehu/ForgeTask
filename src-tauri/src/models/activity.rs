use serde::Serialize;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ActivityLog {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub message: String,
    pub created_at: String,
}
