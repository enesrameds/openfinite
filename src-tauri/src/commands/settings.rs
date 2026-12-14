use tauri::{AppHandle, Emitter, State};
use tauri_plugin_autostart::ManagerExt;

use crate::models::settings::AppSettings;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.sync.settings())
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let previous = state.sync.settings();
    let sanitized = settings.sanitized();
    if previous.launch_at_startup != sanitized.launch_at_startup {
        let manager = app.autolaunch();
        if sanitized.launch_at_startup {
            manager.enable().map_err(|error| error.to_string())?;
        } else {
            manager.disable().map_err(|error| error.to_string())?;
        }
    }
    let saved = state.sync.update_settings(sanitized)?;
    if previous.widget_enabled != saved.widget_enabled {
        crate::widget::apply(&app, saved.widget_enabled)?;
    }
    let _ = app.emit("settings://updated", &saved);
    Ok(saved)
}
