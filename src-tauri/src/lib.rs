#![deny(missing_docs)]
//! My2FAuth backend library.
//!
//! This crate contains the Rust side of the Tauri desktop application,
//! including local SQLite persistence, OTP generation, import/export,
//! encryption at rest, backups, and desktop integration.

pub mod commands;
pub mod crypto;
pub mod db;
pub mod desktop;
pub mod domain;
pub mod error;
pub mod icons;
pub mod import_export;
pub mod otp;
pub mod qr;
pub mod state;

use tauri_plugin_autostart::MacosLauncher;

use crate::db::connection::open_database;
use crate::desktop::tray::setup_tray;
use crate::state::AppState;

/// Builds and runs the Tauri application.
pub fn run() {
    let db = open_database().expect("初始化 My2FAuth 数据库失败");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .manage(AppState::new(db))
        .setup(|app| {
            setup_tray(app)?;
            Ok(())
        })
        .invoke_handler(crate::my2fauth_commands!())
        .run(tauri::generate_context!())
        .expect("error while running My2FAuth");
}
