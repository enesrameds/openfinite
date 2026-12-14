pub mod classifier;
pub mod commands;
pub mod models;
pub mod notifications;
pub mod parser;
pub mod services;
pub mod state;
pub mod storage;
pub mod widget;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

use crate::services::http::HttpClient;
use crate::services::scheduler::start_scheduler;
use crate::services::sync::SyncManager;
use crate::state::AppState;
use crate::storage::Storage;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::dashboard::get_dashboard,
            commands::dashboard::get_model_detail,
            commands::dashboard::get_changes,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::sync::sync_now,
            commands::sources::get_app_info,
            commands::sources::open_source_url,
            commands::widget::show_widget,
            commands::widget::hide_widget,
            commands::widget::show_main_window,
            commands::widget::set_widget_locked,
            commands::widget::snap_widget,
        ])
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| format!("could not resolve app data directory: {error}"))?;
            let storage = Arc::new(
                Storage::open(data_dir.join("openfinite.redb"))
                    .map_err(|error| format!("could not open local storage: {error}"))?,
            );
            let settings = storage
                .load_settings()
                .map_err(|error| format!("could not load settings: {error}"))?;
            let http = HttpClient::new().map_err(|error| error.to_string())?;
            let sync = Arc::new(
                SyncManager::new(storage, http, settings.clone())
                    .map_err(|error| error.to_string())?,
            );

            app.manage(AppState {
                sync: sync.clone(),
                quitting: AtomicBool::new(false),
            });

            // Reconcile the OS startup entry with the persisted preference.
            let autolaunch = app.autolaunch();
            let enabled = autolaunch.is_enabled().unwrap_or(false);
            if settings.launch_at_startup && !enabled {
                let _ = autolaunch.enable();
            } else if !settings.launch_at_startup && enabled {
                let _ = autolaunch.disable();
            }

            setup_tray(app)?;
            start_scheduler(app.handle().clone(), sync);
            let _ = widget::restore_position(app.handle(), &settings);
            widget::configure(app.handle());
            widget::start_desktop_watch(app.handle().clone());
            if settings.widget_enabled {
                let _ = widget::show(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window.label() == widget::WIDGET_LABEL {
                    api.prevent_close();
                    let _ = widget::hide(window.app_handle());
                } else {
                    let state = window.app_handle().state::<AppState>();
                    if state.sync.settings().close_to_tray && !state.quitting.load(Ordering::SeqCst)
                    {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
            WindowEvent::Resized(_)
                if window.label() == "main" && window.is_minimized().unwrap_or(false) =>
            {
                let state = window.app_handle().state::<AppState>();
                if state.sync.settings().minimize_to_tray && window.is_visible().unwrap_or(true) {
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running OpenFinite");
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "Show OpenFinite", true, None::<&str>)?;
    let widget = MenuItem::with_id(app, "widget", "Toggle desktop widget", true, None::<&str>)?;
    let sync = MenuItem::with_id(app, "sync", "Sync now", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &widget, &sync, &separator, &quit])?;

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or("application icon is missing")?;

    TrayIconBuilder::with_id("openfinite-tray")
        .icon(icon)
        .tooltip("OpenFinite")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "widget" => {
                let state = app.state::<AppState>();
                let visible = app
                    .get_webview_window(widget::WIDGET_LABEL)
                    .and_then(|window| window.is_visible().ok())
                    .unwrap_or(false);
                let _ = commands::widget::set_widget_enabled(app, &state, !visible);
            }
            "sync" => {
                let state = app.state::<AppState>();
                let manager = state.sync.clone();
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = manager.sync(Some(&handle)).await;
                });
            }
            "quit" => {
                let state = app.state::<AppState>();
                state.quitting.store(true, Ordering::SeqCst);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

pub(crate) fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
