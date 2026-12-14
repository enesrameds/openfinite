use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::models::SourceKind;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub key: String,
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub storage_path: String,
    pub schema_version: u64,
    pub sources: Vec<SourceInfo>,
}

#[tauri::command]
pub fn get_app_info(state: State<'_, AppState>) -> Result<AppInfo, String> {
    let storage = state.sync.storage();
    Ok(AppInfo {
        name: "OpenFinite".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        storage_path: storage.path().display().to_string(),
        schema_version: storage
            .schema_version()
            .map_err(|error| error.to_string())?,
        sources: SourceKind::ALL
            .into_iter()
            .map(|source| SourceInfo {
                key: source.key().into(),
                label: source.label().into(),
                url: source.url().into(),
            })
            .collect(),
    })
}

#[tauri::command]
pub fn open_source_url(app: AppHandle, url: String) -> Result<(), String> {
    let parsed =
        reqwest::Url::parse(&url).map_err(|_| "The source link is not a valid URL.".to_string())?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("opencode.ai") {
        return Err("Only official opencode.ai links can be opened.".into());
    }
    app.opener()
        .open_url(parsed.as_str(), None::<&str>)
        .map_err(|error| error.to_string())
}
