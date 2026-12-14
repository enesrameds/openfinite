use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::services::sync::SyncManager;

pub struct AppState {
    pub sync: Arc<SyncManager>,
    pub quitting: AtomicBool,
}
