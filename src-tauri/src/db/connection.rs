//! SQLite connection creation and app data path resolution.

use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;

use crate::db::migrations::run_migrations;
use crate::error::{AppError, Result};

/// Returns the app data directory used by Vaultick.
pub fn app_data_dir() -> Result<PathBuf> {
    let base = dirs_next::data_dir()
        .or_else(dirs_next::data_local_dir)
        .ok_or_else(|| AppError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "未找到应用数据目录")))?;
    Ok(base.join("Vaultick"))
}

/// Returns the SQLite database path.
pub fn database_path() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("vaultick.sqlite3"))
}

fn migrate_legacy_database_if_needed(target_db: &PathBuf) -> Result<()> {
    if target_db.exists() {
        return Ok(());
    }
    if let Some(base) = dirs_next::data_dir().or_else(dirs_next::data_local_dir) {
        let legacy_db = base.join("My2FAuth").join("my2fauth.sqlite3");
        if legacy_db.exists() {
            fs::copy(&legacy_db, target_db)?;
        }
    }
    Ok(())
}

/// Opens and initializes the application SQLite database.
pub fn open_database() -> Result<Connection> {
    let dir = app_data_dir()?;
    fs::create_dir_all(&dir)?;
    let db_path = database_path()?;
    migrate_legacy_database_if_needed(&db_path)?;
    let conn = Connection::open(db_path)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "DELETE")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    run_migrations(&conn)?;
    Ok(conn)
}
