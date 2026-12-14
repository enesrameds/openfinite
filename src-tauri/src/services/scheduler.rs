use std::sync::Arc;
use std::time::Duration;

use tauri::AppHandle;

use crate::services::sync::SyncManager;

/// Starts the background refresh loop. The loop checks every 30 seconds so
/// interval changes take effect without restarting the application.
pub fn start_scheduler(app: AppHandle, manager: Arc<SyncManager>) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(3)).await;
        loop {
            if manager.should_sync() {
                let _ = manager.sync(Some(&app)).await;
            }
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
    });
}
