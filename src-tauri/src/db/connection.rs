//! SQLite connection creation and app data path resolution.

use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;

use crate::db::migrations::run_migrations;
use crate::error::{AppError, Result};

/// Returns the app data directory used by My2FAuth.
pub fn app_data_dir() -> Result<PathBuf> {
    let base = dirs_next::data_dir()
        .or_else(dirs_next::data_local_dir)
        .ok_or_else(|| AppError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "app data directory not found")))?;
    Ok(base.join("My2FAuth"))
}

/// Returns the SQLite database path.
pub fn database_path() -> Result<PathBuf> {
    Ok(app_data_dir()?.join("my2fauth.sqlite3"))
}

/// Opens and initializes the application SQLite database.
pub fn open_database() -> Result<Connection> {
    let dir = app_data_dir()?;
    fs::create_dir_all(&dir)?;
    let conn = Connection::open(database_path()?)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "journal_mode", "DELETE")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    run_migrations(&conn)?;
    Ok(conn)
}
