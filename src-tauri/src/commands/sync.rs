use tauri::{AppHandle, State};

use crate::services::sync::SyncReport;
use crate::state::AppState;

#[tauri::command]
pub async fn sync_now(app: AppHandle, state: State<'_, AppState>) -> Result<SyncReport, String> {
    state
        .sync
        .sync(Some(&app))
        .await
        .map_err(|error| error.to_string())
}
