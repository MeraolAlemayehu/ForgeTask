use tauri::State;

use super::AppState;
use crate::errors::AppResult;
use crate::models::activity::ActivityLog;
use crate::models::analytics::{Analytics, DashboardData};
use crate::repositories::activity_repo;
use crate::services::{analytics_service, dashboard_service};
use crate::utils::dates::today_local;

#[tauri::command]
pub async fn get_dashboard(state: State<'_, AppState>) -> AppResult<DashboardData> {
    dashboard_service::get(&state.pool, today_local()).await
}

#[tauri::command]
pub async fn get_analytics(state: State<'_, AppState>) -> AppResult<Analytics> {
    analytics_service::get(&state.pool, today_local()).await
}

#[tauri::command]
pub async fn list_activity(state: State<'_, AppState>, limit: Option<i64>) -> AppResult<Vec<ActivityLog>> {
    let mut conn = state.pool.acquire().await?;
    activity_repo::recent(&mut conn, limit.unwrap_or(50)).await
}
