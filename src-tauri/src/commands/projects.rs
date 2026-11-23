use tauri::State;

use super::AppState;
use crate::errors::AppResult;
use crate::models::project::{ProjectInput, ProjectSummary};
use crate::services::project_service;

#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> AppResult<Vec<ProjectSummary>> {
    project_service::list(&state.pool).await
}

#[tauri::command]
pub async fn get_project(state: State<'_, AppState>, id: String) -> AppResult<ProjectSummary> {
    project_service::get(&state.pool, &id).await
}

#[tauri::command]
pub async fn create_project(state: State<'_, AppState>, input: ProjectInput) -> AppResult<ProjectSummary> {
    project_service::create(&state.pool, input).await
}

#[tauri::command]
pub async fn update_project(state: State<'_, AppState>, id: String, input: ProjectInput) -> AppResult<ProjectSummary> {
    project_service::update(&state.pool, &id, input).await
}

#[tauri::command]
pub async fn delete_project(state: State<'_, AppState>, id: String) -> AppResult<()> {
    project_service::delete(&state.pool, &id).await
}
