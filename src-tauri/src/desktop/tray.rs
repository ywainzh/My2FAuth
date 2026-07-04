//! System tray menu setup and window show/hide helpers.

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager};

use crate::error::{desktop_error, Result};

/// Creates the application tray icon and menu.
pub fn setup_tray(app: &mut App) -> Result<()> {
    let show = MenuItem::with_id(app, "show", "显示 My2FAuth", true, None::<&str>)
        .map_err(desktop_error)?;
    let hide = MenuItem::with_id(app, "hide", "隐藏到托盘", true, None::<&str>)
        .map_err(desktop_error)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)
        .map_err(desktop_error)?;
    let menu = Menu::with_items(app, &[&show, &hide, &quit]).map_err(desktop_error)?;
    TrayIconBuilder::new()
        .menu(&menu)
        .icon(app.default_window_icon().cloned().ok_or_else(|| {
            crate::error::AppError::Desktop("缺少应用图标".to_string())
        })?)
        .tooltip("My2FAuth 本地验证器")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => {
                let _ = show_main_window(app);
            }
            "hide" => {
                let _ = hide_main_window(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = show_main_window(tray.app_handle());
            }
        })
        .build(app)
        .map_err(desktop_error)?;
    Ok(())
}

/// Shows and focuses the main application window.
pub fn show_main_window(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(desktop_error)?;
        window.set_focus().map_err(desktop_error)?;
    }
    Ok(())
}

/// Hides the main application window.
pub fn hide_main_window(app: &AppHandle) -> Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(desktop_error)?;
    }
    Ok(())
}
