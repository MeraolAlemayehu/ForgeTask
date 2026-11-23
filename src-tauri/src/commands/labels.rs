use tauri::State;

use super::AppState;
use crate::errors::AppResult;
use crate::models::taxonomy::{Label, LabelInput};
use crate::repositories::taxonomy_repo::Kind;
use crate::services::taxonomy_service as svc;

#[tauri::command]
pub async fn list_categories(state: State<'_, AppState>) -> AppResult<Vec<Label>> {
    svc::list(&state.pool, Kind::Category).await
}

#[tauri::command]
pub async fn create_category(state: State<'_, AppState>, input: LabelInput) -> AppResult<Label> {
    svc::create(&state.pool, Kind::Category, input).await
}

#[tauri::command]
pub async fn update_category(state: State<'_, AppState>, id: String, input: LabelInput) -> AppResult<Label> {
    svc::update(&state.pool, Kind::Category, &id, input).await
}

#[tauri::command]
pub async fn delete_category(state: State<'_, AppState>, id: String) -> AppResult<()> {
    svc::delete(&state.pool, Kind::Category, &id).await
}

#[tauri::command]
pub async fn list_tags(state: State<'_, AppState>) -> AppResult<Vec<Label>> {
    svc::list(&state.pool, Kind::Tag).await
}

#[tauri::command]
pub async fn create_tag(state: State<'_, AppState>, input: LabelInput) -> AppResult<Label> {
    svc::create(&state.pool, Kind::Tag, input).await
}

#[tauri::command]
pub async fn update_tag(state: State<'_, AppState>, id: String, input: LabelInput) -> AppResult<Label> {
    svc::update(&state.pool, Kind::Tag, &id, input).await
}

#[tauri::command]
pub async fn delete_tag(state: State<'_, AppState>, id: String) -> AppResult<()> {
    svc::delete(&state.pool, Kind::Tag, &id).await
}
