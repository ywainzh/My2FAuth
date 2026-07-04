//! Local SQLite backup creation and metadata recording.

use std::fs;
use std::io::Read;
use std::path::Path;

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use crate::db::connection::database_path;
use crate::db::models::BackupRow;
use crate::desktop::paths::{backup_file_path, now_string};
use crate::error::Result;

/// Creates a filesystem backup of the SQLite database and records metadata.
pub fn create_backup(conn: &Connection, reason: &str) -> Result<BackupRow> {
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    let source = database_path()?;
    let destination = backup_file_path(reason)?;
    fs::copy(&source, &destination)?;
    let digest = sha256_file(&destination)?;
    let now = now_string();
    conn.execute(
        "INSERT INTO backups(path, sha256, reason, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            destination.to_string_lossy().to_string(),
            digest,
            reason,
            now
        ],
    )?;
    let id = conn.last_insert_rowid();
    Ok(BackupRow {
        id,
        path: destination.to_string_lossy().to_string(),
        sha256: digest,
        reason: reason.to_string(),
        created_at: now,
    })
}

/// Lists recorded backups newest first.
pub fn list_backups(conn: &Connection) -> Result<Vec<BackupRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, sha256, reason, created_at FROM backups ORDER BY created_at DESC, id DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(BackupRow {
            id: row.get(0)?,
            path: row.get(1)?,
            sha256: row.get(2)?,
            reason: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(Into::into)
}

/// Computes a SHA-256 digest for a file.
pub fn sha256_file(path: impl AsRef<Path>) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 16 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}
