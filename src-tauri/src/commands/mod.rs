//! Tauri commands: thin wrappers that unpack arguments, call a service and return the result.
//! Errors serialise as `{ code, message }`.

use std::path::PathBuf;

use sqlx::SqlitePool;

pub mod insights;
pub mod labels;
pub mod notify;
pub mod projects;
pub mod system;
pub mod tasks;

/// Shared application state managed by Tauri.
pub struct AppState {
    pub pool: SqlitePool,
    pub db_path: PathBuf,
}
