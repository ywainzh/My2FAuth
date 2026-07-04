//! Authentication and profile lifecycle commands.

use tauri::State;

use crate::db::repositories::{crypto_keys, settings};
use crate::domain::settings::{AppStatus, SessionState};
use crate::error::Result;
use crate::state::AppState;

/// Returns initialization, lock, encryption, and account count status.
#[tauri::command]
pub fn get_app_status(state: State<'_, AppState>) -> Result<AppStatus> {
    let conn = state.db.lock().expect("db mutex poisoned");
    settings::app_status(&conn, state.dek().is_some())
}

/// Initializes the local single-user profile.
#[tauri::command]
pub fn setup_profile(
    state: State<'_, AppState>,
    password: String,
    display_name: String,
) -> Result<SessionState> {
    let conn = state.db.lock().expect("db mutex poisoned");
    settings::setup_profile(&conn, &password, &display_name)
}

/// Unlocks the app and loads the data encryption key when encryption is enabled.
#[tauri::command]
pub fn unlock(state: State<'_, AppState>, password: String) -> Result<SessionState> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let display_name = settings::verify_profile_password(&conn, &password)?;
    let encryption_enabled = settings::encryption_enabled(&conn)?;
    if let Some(dek) = crypto_keys::unlock_dek(&conn, &password)? {
        state.set_dek(dek);
    }
    Ok(SessionState {
        initialized: true,
        locked: encryption_enabled && state.dek().is_none(),
        encryption_enabled,
        display_name,
    })
}

/// Locks the app by clearing in-memory encryption keys.
#[tauri::command]
pub fn lock(state: State<'_, AppState>) -> Result<()> {
    state.clear_dek();
    Ok(())
}

/// Changes the profile password and rewraps the encryption key if needed.
#[tauri::command]
pub fn change_password(
    state: State<'_, AppState>,
    old_password: String,
    new_password: String,
) -> Result<()> {
    let conn = state.db.lock().expect("db mutex poisoned");
    settings::change_profile_password(&conn, &old_password, &new_password)?;
    if let Some(dek) = state.dek() {
        crypto_keys::change_encryption_password(&conn, dek.as_slice(), &new_password)?;
    }
    Ok(())
}
