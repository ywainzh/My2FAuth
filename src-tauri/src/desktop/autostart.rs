//! Thin wrappers for autostart commands.

use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::error::{desktop_error, Result};

/// Enables or disables launching My2FAuth when Windows starts.
pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<bool> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(desktop_error)?;
    } else {
        manager.disable().map_err(desktop_error)?;
    }
    manager.is_enabled().map_err(desktop_error)
}

/// Returns whether autostart is currently enabled.
pub fn is_autostart_enabled(app: &AppHandle) -> Result<bool> {
    app.autolaunch().is_enabled().map_err(desktop_error)
}

/// Returns the main window if it exists.
pub fn main_window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    app.get_webview_window("main")
}
