//! Backup commands.

use tauri::State;

use crate::db::models::BackupRow;
use crate::desktop::backup::{self, BackupStatus};
use crate::error::Result;
use crate::state::AppState;

/// Creates a multi-format local backup folder (SQLite, JSON, Google Authenticator QR).
#[tauri::command]
pub fn create_backup(state: State<'_, AppState>, reason: Option<String>) -> Result<BackupRow> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    backup::create_backup(
        &conn,
        dek.as_deref().map(|key| key.as_slice()),
        reason.as_deref().unwrap_or("manual"),
    )
}

/// Lists local backup metadata.
#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Result<Vec<BackupRow>> {
    let conn = state.db.lock().expect("db mutex poisoned");
    backup::list_backups(&conn)
}

/// Returns whether current vault data is covered by an up-to-date backup.
#[tauri::command]
pub fn get_backup_status(state: State<'_, AppState>) -> Result<BackupStatus> {
    let conn = state.db.lock().expect("db mutex poisoned");
    backup::get_backup_status(&conn)
}

/// Opens the local backup directory in the system file manager, highlighting a backup file when present.
#[tauri::command]
pub fn open_backup_dir(path: Option<String>) -> Result<()> {
    backup::open_backup_dir(path.as_deref())
}
