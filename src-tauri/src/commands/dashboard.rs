use tauri::State;

use crate::models::{ChangeRecord, DashboardData, ModelDetail};
use crate::services::dashboard::build_dashboard;
use crate::state::AppState;

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardData, String> {
    build_dashboard(&state.sync)
}

#[tauri::command]
pub fn get_model_detail(
    model_id: String,
    state: State<'_, AppState>,
) -> Result<Option<ModelDetail>, String> {
    let storage = state.sync.storage();
    let snapshot = storage
        .load_latest_snapshot()
        .map_err(|error| error.to_string())?;
    let Some(snapshot) = snapshot else {
        return Ok(None);
    };
    let Some(model) = snapshot
        .models
        .into_iter()
        .find(|model| model.id == model_id)
    else {
        return Ok(None);
    };
    let changes = storage
        .load_changes_for_model(&model.id, 100)
        .map_err(|error| error.to_string())?;
    Ok(Some(ModelDetail { model, changes }))
}

#[tauri::command]
pub fn get_changes(
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Result<Vec<ChangeRecord>, String> {
    state
        .sync
        .storage()
        .load_recent_changes(limit.unwrap_or(100).clamp(1, 500))
        .map_err(|error| error.to_string())
}
