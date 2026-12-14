use tauri::{AppHandle, Emitter, State};

use crate::models::settings::AppSettings;
use crate::state::AppState;

#[tauri::command]
pub fn show_widget(app: AppHandle, state: State<'_, AppState>) -> Result<AppSettings, String> {
    set_widget_enabled(&app, &state, true)
}

#[tauri::command]
pub fn hide_widget(app: AppHandle, state: State<'_, AppState>) -> Result<AppSettings, String> {
    set_widget_enabled(&app, &state, false)
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    crate::show_main_window(&app);
    Ok(())
}

#[tauri::command]
pub fn set_widget_locked(
    app: AppHandle,
    locked: bool,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let mut settings = state.sync.settings();
    settings.widget_locked = locked;
    if locked {
        let (x, y) = crate::widget::current_position(&app)?;
        settings.widget_x = Some(x);
        settings.widget_y = Some(y);
    }
    let saved = state.sync.update_settings(settings)?;
    let _ = app.emit("settings://updated", &saved);
    Ok(saved)
}

#[tauri::command]
pub fn snap_widget(
    app: AppHandle,
    region: String,
    state: State<'_, AppState>,
) -> Result<AppSettings, String> {
    let (x, y) = crate::widget::snap_to_region(&app, &region)?;
    let mut settings = state.sync.settings();
    settings.widget_locked = true;
    settings.widget_x = Some(x);
    settings.widget_y = Some(y);
    let saved = state.sync.update_settings(settings)?;
    let _ = app.emit("settings://updated", &saved);
    Ok(saved)
}

pub(crate) fn set_widget_enabled(
    app: &AppHandle,
    state: &AppState,
    enabled: bool,
) -> Result<AppSettings, String> {
    let mut settings = state.sync.settings();
    settings.widget_enabled = enabled;
    let saved = state.sync.update_settings(settings)?;
    crate::widget::apply(app, enabled)?;
    let _ = app.emit("settings://updated", &saved);
    Ok(saved)
}
