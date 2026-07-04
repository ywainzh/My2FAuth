//! Desktop integration commands.

use tauri::AppHandle;

use crate::desktop::{autostart, tray};
use crate::error::Result;

/// Enables or disables launch at login.
#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool> {
    autostart::set_autostart(&app, enabled)
}

/// Returns whether launch at login is enabled.
#[tauri::command]
pub fn is_autostart_enabled(app: AppHandle) -> Result<bool> {
    autostart::is_autostart_enabled(&app)
}

/// Shows the main application window.
#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<()> {
    tray::show_main_window(&app)
}

/// Hides the main window to tray.
#[tauri::command]
pub fn hide_to_tray(app: AppHandle) -> Result<()> {
    tray::hide_main_window(&app)
}

/// Quits the application.
#[tauri::command]
pub fn quit_app(app: AppHandle) -> Result<()> {
    app.exit(0);
    Ok(())
}
