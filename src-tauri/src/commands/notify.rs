//! Native deadline notifications.

use std::time::Duration;

use sqlx::SqlitePool;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::errors::{AppError, AppResult};
use crate::services::notification_service;
use crate::utils::dates::today_local;

pub fn show(app: &AppHandle, title: &str, body: &str) -> AppResult<()> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| AppError::Internal(format!("Could not show the notification: {e}")))
}

/// Sends today's digest if notifications are enabled and none was sent yet today.
pub async fn check_deadlines(app: &AppHandle, pool: &SqlitePool) -> AppResult<()> {
    let today = today_local();
    if let Some(digest) = notification_service::due_digest(pool, today).await? {
        show(app, &digest.title, &digest.body)?;
        notification_service::mark_sent(pool, today).await?;
    }
    Ok(())
}

/// Checks shortly after start-up and then every 15 minutes (this also covers midnight roll-over
/// and the user switching notifications on while the app is running).
pub fn spawn_scheduler(app: AppHandle, pool: SqlitePool) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(8)).await;
        loop {
            if let Err(e) = check_deadlines(&app, &pool).await {
                eprintln!("deadline check failed: {e}");
            }
            tokio::time::sleep(Duration::from_secs(15 * 60)).await;
        }
    });
}
