use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow};

use crate::models::settings::AppSettings;

pub const WIDGET_LABEL: &str = "widget";
pub const REGIONS: [&str; 4] = ["top_left", "top_right", "bottom_left", "bottom_right"];
const WIDGET_MARGIN: f64 = 20.0;
const WIDGET_BOTTOM_OFFSET: f64 = 64.0;

static WIDGET_DESIRED_VISIBLE: AtomicBool = AtomicBool::new(false);

pub fn show(app: &AppHandle) -> Result<(), String> {
    WIDGET_DESIRED_VISIBLE.store(true, Ordering::SeqCst);
    let window = widget_window(app)?;
    show_without_activating(&window)
}

pub fn hide(app: &AppHandle) -> Result<(), String> {
    WIDGET_DESIRED_VISIBLE.store(false, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window(WIDGET_LABEL) {
        window.hide().map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn apply(app: &AppHandle, enabled: bool) -> Result<(), String> {
    if enabled {
        show(app)
    } else {
        hide(app)
    }
}

pub fn toggle(app: &AppHandle) -> Result<bool, String> {
    let window = widget_window(app)?;
    if window.is_visible().unwrap_or(false) {
        hide(app)?;
        Ok(false)
    } else {
        show(app)?;
        Ok(true)
    }
}

/// Win+D (Show Desktop) can minimize, hide or cover normal windows. The
/// widget is a desktop surface, so keep it above the desktop while the desktop
/// is shown and below all normal windows otherwise.
pub fn start_desktop_watch(app: AppHandle) {
    std::thread::spawn(move || {
        let mut desktop_shown = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(350));
            if !WIDGET_DESIRED_VISIBLE.load(Ordering::SeqCst) {
                continue;
            }
            let Some(window) = app.get_webview_window(WIDGET_LABEL) else {
                continue;
            };
            let widget_hwnd = native_hwnd(&window);
            if let Some((progman_index, total)) = desktop_z_state(widget_hwnd) {
                desktop_shown = progman_index < (total / 2).max(8);
            }

            let hidden = !window.is_visible().unwrap_or(true);
            let minimized = window.is_minimized().unwrap_or(false);
            if hidden || minimized {
                let _ = show_without_activating(&window);
            }

            let foreground = foreground_window();
            if desktop_shown {
                set_window_z_order(&window, true);
            } else if foreground != widget_hwnd {
                set_window_z_order(&window, false);
            }
        }
    });
}

fn is_desktop_class(class: &str) -> bool {
    class.eq_ignore_ascii_case("Progman") || class.eq_ignore_ascii_case("WorkerW")
}

#[cfg(windows)]
fn desktop_z_state(widget_hwnd: Option<*mut std::ffi::c_void>) -> Option<(usize, usize)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetTopWindow, GetWindow, IsWindowVisible, GW_HWNDNEXT,
    };

    let mut hwnd = unsafe { GetTopWindow(std::ptr::null_mut()) };
    let mut total = 0usize;
    let mut progman = None;
    while !hwnd.is_null() {
        if unsafe { IsWindowVisible(hwnd) } != 0 {
            let mut buffer = [0u16; 256];
            let length = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
            if length > 0 {
                let class = String::from_utf16_lossy(&buffer[..length as usize]);
                if progman.is_none() && is_desktop_class(&class) {
                    progman = Some(total);
                }
            }
            total += 1;
        }
        hwnd = unsafe { GetWindow(hwnd, GW_HWNDNEXT) };
    }
    progman.map(|index| (index, total))
}

#[cfg(not(windows))]
fn desktop_z_state(_widget_hwnd: Option<*mut std::ffi::c_void>) -> Option<(usize, usize)> {
    None
}

#[cfg(windows)]
fn native_hwnd(window: &WebviewWindow) -> Option<*mut std::ffi::c_void> {
    window.hwnd().ok().map(|hwnd| hwnd.0)
}

#[cfg(not(windows))]
fn native_hwnd(_window: &WebviewWindow) -> Option<*mut std::ffi::c_void> {
    None
}

#[cfg(windows)]
fn foreground_window() -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        None
    } else {
        Some(hwnd)
    }
}

#[cfg(not(windows))]
fn foreground_window() -> Option<*mut std::ffi::c_void> {
    None
}

#[cfg(windows)]
fn set_window_z_order(window: &WebviewWindow, top: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_BOTTOM, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    unsafe {
        if top {
            SetWindowPos(
                hwnd.0,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        } else {
            SetWindowPos(
                hwnd.0,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            SetWindowPos(
                hwnd.0,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(windows))]
fn set_window_z_order(_window: &WebviewWindow, _top: bool) {}

pub fn configure(app: &AppHandle) {
    let Some(window) = app.get_webview_window(WIDGET_LABEL) else {
        return;
    };
    // Re-apply after creation so the Windows undecorated resize handler is
    // attached even when the initial window configuration was not resizable.
    let _ = window.set_resizable(true);
    let _ = window.set_always_on_top(false);
    let _ = window.set_always_on_bottom(false);
    let _ = window.set_min_size(Some(tauri::LogicalSize::new(320.0, 232.0)));
    let _ = window.set_max_size(Some(tauri::LogicalSize::new(640.0, 520.0)));
}

pub fn restore_position(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let Some(window) = app.get_webview_window(WIDGET_LABEL) else {
        return Ok(());
    };
    let monitor = monitor_for(app)?;
    let size = window.outer_size().map_err(|error| error.to_string())?;
    let scale = monitor.scale_factor();
    let monitor_pos = monitor.position();
    let monitor_size = monitor.size();
    let min_x = monitor_pos.x;
    let min_y = monitor_pos.y;
    let max_x = monitor_pos.x + monitor_size.width as i32 - size.width as i32;
    let max_y = monitor_pos.y + monitor_size.height as i32 - size.height as i32;

    if let (Some(x), Some(y)) = (settings.widget_x, settings.widget_y) {
        let position = PhysicalPosition::new(x.clamp(min_x, max_x), y.clamp(min_y, max_y));
        move_window(&window, position.x, position.y)
    } else {
        let position = region_position(&monitor, size.width, size.height, "bottom_right", scale);
        move_window(&window, position.x, position.y)
    }
}

pub fn snap_to_region(app: &AppHandle, region: &str) -> Result<(i32, i32), String> {
    if !REGIONS.contains(&region) {
        return Err("Unknown widget region.".into());
    }
    let window = widget_window(app)?;
    let monitor = monitor_for(app)?;
    let size = window.outer_size().map_err(|error| error.to_string())?;
    let position = region_position(
        &monitor,
        size.width,
        size.height,
        region,
        monitor.scale_factor(),
    );
    move_window(&window, position.x, position.y)?;
    Ok((position.x, position.y))
}

pub fn current_position(app: &AppHandle) -> Result<(i32, i32), String> {
    let window = widget_window(app)?;
    let position = window.outer_position().map_err(|error| error.to_string())?;
    Ok((position.x, position.y))
}

fn widget_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(WIDGET_LABEL)
        .ok_or_else(|| "The desktop widget window is not available.".to_string())
}

fn monitor_for(app: &AppHandle) -> Result<tauri::Monitor, String> {
    if let Some(main) = app.get_webview_window("main") {
        if let Ok(Some(monitor)) = main.current_monitor() {
            return Ok(monitor);
        }
    }
    app.primary_monitor()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "No monitor is available.".to_string())
}

fn region_position(
    monitor: &tauri::Monitor,
    window_width: u32,
    window_height: u32,
    region: &str,
    scale: f64,
) -> PhysicalPosition<i32> {
    let pos = monitor.position();
    let size = monitor.size();
    let margin = (WIDGET_MARGIN * scale).round() as i32;
    let bottom_offset = (WIDGET_BOTTOM_OFFSET * scale).round() as i32;
    let left = pos.x + margin;
    let right = pos.x + size.width as i32 - window_width as i32 - margin;
    let top = pos.y + margin;
    let bottom = pos.y + size.height as i32 - window_height as i32 - bottom_offset;
    match region {
        "top_left" => PhysicalPosition::new(left, top),
        "top_right" => PhysicalPosition::new(right, top),
        "bottom_left" => PhysicalPosition::new(left, bottom),
        _ => PhysicalPosition::new(right, bottom),
    }
}

#[cfg(windows)]
fn show_without_activating(window: &WebviewWindow) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindow, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SW_SHOWNOACTIVATE,
    };

    let hwnd = window.hwnd().map_err(|error| error.to_string())?;
    unsafe {
        ShowWindow(hwnd.0, SW_SHOWNOACTIVATE);
        SetWindowPos(
            hwnd.0,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    Ok(())
}

#[cfg(not(windows))]
fn show_without_activating(window: &WebviewWindow) -> Result<(), String> {
    window.show().map_err(|error| error.to_string())
}

#[cfg(windows)]
fn move_window(window: &WebviewWindow, x: i32, y: i32) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let hwnd = window.hwnd().map_err(|error| error.to_string())?;
    let result = unsafe {
        SetWindowPos(
            hwnd.0,
            std::ptr::null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    if result == 0 {
        Err("Windows could not move the widget window.".into())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn move_window(window: &WebviewWindow, x: i32, y: i32) -> Result<(), String> {
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|error| error.to_string())
}
