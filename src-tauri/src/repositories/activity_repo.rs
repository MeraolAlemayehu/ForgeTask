use sqlx::SqliteConnection;

use crate::errors::AppResult;
use crate::models::activity::ActivityLog;
use crate::utils::dates::now_utc_string;

pub async fn log(
    conn: &mut SqliteConnection,
    entity_type: &str,
    entity_id: &str,
    action: &str,
    message: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO activity_logs (entity_type, entity_id, action, message, created_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(entity_type)
    .bind(entity_id)
    .bind(action)
    .bind(message)
    .bind(now_utc_string())
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn insert_raw(
    conn: &mut SqliteConnection,
    entity_type: &str,
    entity_id: &str,
    action: &str,
    message: &str,
    created_at: &str,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO activity_logs (entity_type, entity_id, action, message, created_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(entity_type)
    .bind(entity_id)
    .bind(action)
    .bind(message)
    .bind(created_at)
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn recent(conn: &mut SqliteConnection, limit: i64) -> AppResult<Vec<ActivityLog>> {
    Ok(sqlx::query_as::<_, ActivityLog>(
        "SELECT id, entity_type, entity_id, action, message, created_at
         FROM activity_logs ORDER BY created_at DESC, id DESC LIMIT ?",
    )
    .bind(limit.clamp(1, 500))
    .fetch_all(conn)
    .await?)
}

pub async fn all(conn: &mut SqliteConnection) -> AppResult<Vec<ActivityLog>> {
    Ok(sqlx::query_as::<_, ActivityLog>(
        "SELECT id, entity_type, entity_id, action, message, created_at
         FROM activity_logs ORDER BY id",
    )
    .fetch_all(conn)
    .await?)
}

pub async fn delete_all(conn: &mut SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM activity_logs").execute(conn).await?;
    Ok(())
}
