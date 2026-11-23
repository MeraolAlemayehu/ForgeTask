use tauri::State;

use super::AppState;
use crate::errors::AppResult;
use crate::models::task::{Task, TaskFilter, TaskInput, TaskStatus, TodayOverview};
use crate::services::task_service;
use crate::utils::dates::today_local;

#[tauri::command]
pub async fn list_tasks(state: State<'_, AppState>, filter: TaskFilter) -> AppResult<Vec<Task>> {
    task_service::list(&state.pool, &filter).await
}

#[tauri::command]
pub async fn get_task(state: State<'_, AppState>, id: String) -> AppResult<Task> {
    task_service::get(&state.pool, &id).await
}

#[tauri::command]
pub async fn create_task(state: State<'_, AppState>, input: TaskInput) -> AppResult<Task> {
    task_service::create(&state.pool, input).await
}

#[tauri::command]
pub async fn update_task(state: State<'_, AppState>, id: String, input: TaskInput) -> AppResult<Task> {
    task_service::update(&state.pool, &id, input).await
}

#[tauri::command]
pub async fn delete_task(state: State<'_, AppState>, id: String) -> AppResult<()> {
    task_service::delete(&state.pool, &id).await
}

#[tauri::command]
pub async fn set_task_status(state: State<'_, AppState>, id: String, status: TaskStatus) -> AppResult<Task> {
    task_service::set_status(&state.pool, &id, status).await
}

#[tauri::command]
pub async fn move_task(
    state: State<'_, AppState>,
    id: String,
    status: TaskStatus,
    position: Option<f64>,
) -> AppResult<Task> {
    task_service::move_task(&state.pool, &id, status, position).await
}

#[tauri::command]
pub async fn get_today(state: State<'_, AppState>) -> AppResult<TodayOverview> {
    task_service::today_overview(&state.pool, today_local()).await
}
