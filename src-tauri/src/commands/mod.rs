pub mod dashboard;
pub mod settings;
pub mod sources;
pub mod sync;
pub mod widget;

pub use dashboard::{get_changes, get_dashboard, get_model_detail};
pub use settings::{get_settings, update_settings};
pub use sources::{get_app_info, open_source_url};
pub use sync::sync_now;
pub use widget::{hide_widget, set_widget_locked, show_main_window, show_widget, snap_widget};
