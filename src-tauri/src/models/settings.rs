use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub refresh_interval_minutes: u64,
    pub notifications_enabled: bool,
    pub notify_new_models: bool,
    pub notify_unlimited_changes: bool,
    pub notify_pricing_changes: bool,
    pub notify_availability_changes: bool,
    pub minimize_to_tray: bool,
    pub close_to_tray: bool,
    pub launch_at_startup: bool,
    pub widget_enabled: bool,
    pub widget_locked: bool,
    pub widget_x: Option<i32>,
    pub widget_y: Option<i32>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            refresh_interval_minutes: 30,
            notifications_enabled: true,
            notify_new_models: true,
            notify_unlimited_changes: true,
            notify_pricing_changes: true,
            notify_availability_changes: true,
            minimize_to_tray: false,
            close_to_tray: true,
            launch_at_startup: false,
            widget_enabled: false,
            widget_locked: false,
            widget_x: None,
            widget_y: None,
        }
    }
}

impl AppSettings {
    pub fn sanitized(mut self) -> Self {
        self.refresh_interval_minutes = self.refresh_interval_minutes.clamp(1, 1440);
        self
    }
}
