//! Backup commands.

use tauri::State;

use crate::db::models::BackupRow;
use crate::desktop::backup;
use crate::error::Result;
use crate::state::AppState;

/// Creates a local SQLite backup.
#[tauri::command]
pub fn create_backup(state: State<'_, AppState>, reason: Option<String>) -> Result<BackupRow> {
    let conn = state.db.lock().expect("db mutex poisoned");
    backup::create_backup(&conn, reason.as_deref().unwrap_or("manual"))
}

/// Lists local backup metadata.
#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Result<Vec<BackupRow>> {
    let conn = state.db.lock().expect("db mutex poisoned");
    backup::list_backups(&conn)
}

/// Opens the local backup directory in the system file manager, highlighting a backup file when present.
#[tauri::command]
pub fn open_backup_dir(path: Option<String>) -> Result<()> {
    backup::open_backup_dir(path.as_deref())
}
