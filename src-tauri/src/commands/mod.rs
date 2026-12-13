//! Tauri command modules exposed to the Vue frontend.

pub mod accounts;
pub mod auth;
pub mod backup;
pub mod desktop;
pub mod groups;
pub mod icons;
pub mod import_export;
pub mod otp;
pub mod settings;

/// Registers all Tauri commands.
#[macro_export]
macro_rules! vaultick_commands {
    () => {
        tauri::generate_handler![
            crate::commands::auth::get_app_status,
            crate::commands::auth::setup_profile,
            crate::commands::auth::unlock,
            crate::commands::auth::lock,
            crate::commands::auth::change_password,
            crate::commands::accounts::list_accounts,
            crate::commands::accounts::get_account,
            crate::commands::accounts::preview_account_uri,
            crate::commands::accounts::create_account,
            crate::commands::accounts::update_account,
            crate::commands::accounts::delete_accounts,
            crate::commands::accounts::reorder_accounts,
            crate::commands::accounts::reveal_secret,
            crate::commands::accounts::get_account_qr,
            crate::commands::otp::generate_code,
            crate::commands::groups::list_groups,
            crate::commands::groups::create_group,
            crate::commands::groups::update_group,
            crate::commands::groups::delete_group,
            crate::commands::groups::reorder_groups,
            crate::commands::icons::list_icons,
            crate::commands::icons::upload_icon,
            crate::commands::icons::update_icon,
            crate::commands::icons::delete_icon,
            crate::commands::icons::fetch_favicon,
            crate::commands::icons::sync_remote_icons,
            crate::commands::icons::get_default_icon_manifest_url,
            crate::commands::import_export::decode_qr_image,
            crate::commands::import_export::detect_import,
            crate::commands::import_export::parse_import,
            crate::commands::import_export::parse_import_images,
            crate::commands::import_export::parse_import_image_bytes,
            crate::commands::import_export::commit_import,
            crate::commands::import_export::export_accounts,
            crate::commands::settings::enable_encryption,
            crate::commands::settings::disable_encryption,
            crate::commands::settings::get_settings,
            crate::commands::settings::update_settings,
            crate::commands::backup::create_backup,
            crate::commands::backup::list_backups,
            crate::commands::backup::get_backup_status,
            crate::commands::backup::open_backup_dir,
            crate::commands::desktop::set_autostart,
            crate::commands::desktop::is_autostart_enabled,
            crate::commands::desktop::show_main_window,
            crate::commands::desktop::hide_to_tray,
            crate::commands::desktop::quit_app
        ]
    };
}
