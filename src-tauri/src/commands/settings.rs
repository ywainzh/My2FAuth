//! Settings and encryption commands.

use tauri::State;

use crate::db::repositories::{crypto_keys, settings};
use crate::domain::settings::{AppSettings, EncryptionStatus};
use crate::error::{AppError, Result};
use crate::state::AppState;

/// Enables application-layer encryption at rest.
#[tauri::command]
pub fn enable_encryption(state: State<'_, AppState>, password: String) -> Result<EncryptionStatus> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    settings::verify_profile_password(&conn, &password)?;
    let dek = crypto_keys::enable_encryption(&mut conn, &password)?;
    state.set_dek(dek);
    Ok(EncryptionStatus { enabled: true })
}

/// Disables application-layer encryption at rest.
#[tauri::command]
pub fn disable_encryption(state: State<'_, AppState>, password: String) -> Result<EncryptionStatus> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    settings::verify_profile_password(&conn, &password)?;
    let dek = state
        .dek()
        .ok_or_else(|| AppError::Authentication("app is locked".to_string()))?;
    crypto_keys::disable_encryption(&mut conn, dek.as_slice())?;
    state.clear_dek();
    Ok(EncryptionStatus { enabled: false })
}

/// Loads app settings.
#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings> {
    let conn = state.db.lock().expect("db mutex poisoned");
    settings::get_settings(&conn)
}

/// Updates app settings.
#[tauri::command]
pub fn update_settings(state: State<'_, AppState>, settings_data: AppSettings) -> Result<AppSettings> {
    let conn = state.db.lock().expect("db mutex poisoned");
    settings::update_settings(&conn, &settings_data)
}
