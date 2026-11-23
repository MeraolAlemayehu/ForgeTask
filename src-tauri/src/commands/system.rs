use std::collections::HashMap;
use std::path::PathBuf;

use serde::Serialize;
use sqlx::Row;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

use super::{notify, AppState};
use crate::errors::{AppError, AppResult};
use crate::models::data::{ImportMode, ImportSummary};
use crate::services::{data_service, demo_service, settings_service};
use crate::utils::dates::today_local;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<HashMap<String, String>> {
    settings_service::get_all(&state.pool).await
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    values: HashMap<String, String>,
) -> AppResult<HashMap<String, String>> {
    if let Some(v) = values.get("launch_at_startup") {
        let enable = settings_service::validate("launch_at_startup", v)? == "true";
        let manager = app.autolaunch();
        let result = if enable { manager.enable() } else { manager.disable() };
        result.map_err(|e| AppError::Internal(format!("Could not change the start-up setting: {e}")))?;
    }
    settings_service::update(&state.pool, values).await
}

#[derive(Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub platform: &'static str,
    pub database_path: String,
    pub database_size_bytes: u64,
    pub tasks: i64,
    pub projects: i64,
    pub categories: i64,
    pub tags: i64,
}

#[tauri::command]
pub async fn get_app_info(state: State<'_, AppState>) -> AppResult<AppInfo> {
    let row = sqlx::query(
        "SELECT (SELECT COUNT(*) FROM tasks) AS tasks, (SELECT COUNT(*) FROM projects) AS projects,
                (SELECT COUNT(*) FROM categories) AS categories, (SELECT COUNT(*) FROM tags) AS tags",
    )
    .fetch_one(&state.pool)
    .await?;
    Ok(AppInfo {
        name: "ForgeTask",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS,
        database_path: state.db_path.display().to_string(),
        database_size_bytes: std::fs::metadata(&state.db_path).map(|m| m.len()).unwrap_or(0),
        tasks: row.get("tasks"),
        projects: row.get("projects"),
        categories: row.get("categories"),
        tags: row.get("tags"),
    })
}

async fn pick_save_path(app: &AppHandle, file_name: &str) -> Option<PathBuf> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("ForgeTask backup", &["json"])
        .set_file_name(file_name)
        .save_file(move |p| {
            let _ = tx.send(p);
        });
    rx.await.ok().flatten().and_then(|p| p.into_path().ok())
}

async fn pick_open_path(app: &AppHandle) -> Option<PathBuf> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().add_filter("ForgeTask backup", &["json"]).pick_file(move |p| {
        let _ = tx.send(p);
    });
    rx.await.ok().flatten().and_then(|p| p.into_path().ok())
}

/// Opens a "Save as" dialog and writes a JSON backup. Returns the path, or `None` if cancelled.
#[tauri::command]
pub async fn export_data_to_file(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<String>> {
    let name = format!("forgetask-backup-{}.json", today_local().format("%Y-%m-%d"));
    let Some(path) = pick_save_path(&app, &name).await else { return Ok(None) };
    let json = data_service::export_json(&state.pool).await?;
    std::fs::write(&path, json)?;
    Ok(Some(path.display().to_string()))
}

/// Opens a file picker and imports a JSON backup. Returns `None` if cancelled.
#[tauri::command]
pub async fn import_data_from_file(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: ImportMode,
) -> AppResult<Option<ImportSummary>> {
    let Some(path) = pick_open_path(&app).await else { return Ok(None) };
    if std::fs::metadata(&path)?.len() > data_service::MAX_IMPORT_BYTES {
        return Err(AppError::validation("That file is too large to be a ForgeTask backup"));
    }
    let json = std::fs::read_to_string(&path)
        .map_err(|_| AppError::validation("The file could not be read as text"))?;
    Ok(Some(data_service::import_json(&state.pool, &json, mode).await?))
}

#[tauri::command]
pub async fn seed_demo_data(state: State<'_, AppState>) -> AppResult<ImportSummary> {
    demo_service::seed(&state.pool, today_local()).await
}

#[tauri::command]
pub async fn clear_all_data(state: State<'_, AppState>) -> AppResult<()> {
    data_service::clear_all(&state.pool).await
}

#[tauri::command]
pub async fn send_test_notification(app: AppHandle) -> AppResult<()> {
    notify::show(&app, "ForgeTask notifications are on", "You'll get a daily summary of tasks that are overdue or due soon.")
}
