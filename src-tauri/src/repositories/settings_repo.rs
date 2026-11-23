use std::collections::HashMap;

use sqlx::{Row, SqliteConnection};

use crate::errors::AppResult;
use crate::utils::dates::now_utc_string;

pub async fn get_all(conn: &mut SqliteConnection) -> AppResult<HashMap<String, String>> {
    let rows = sqlx::query("SELECT key, value FROM settings").fetch_all(conn).await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.get::<String, _>("key"), r.get::<String, _>("value")))
        .collect())
}

pub async fn set(conn: &mut SqliteConnection, key: &str, value: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO settings (key, value, updated_at) VALUES (?, ?, ?)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .bind(key)
    .bind(value)
    .bind(now_utc_string())
    .execute(conn)
    .await?;
    Ok(())
}

pub async fn delete_all(conn: &mut SqliteConnection) -> AppResult<()> {
    sqlx::query("DELETE FROM settings").execute(conn).await?;
    Ok(())
}
