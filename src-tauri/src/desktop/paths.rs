//! Path and timestamp helpers for the Windows desktop app.

use std::fs;
use std::path::PathBuf;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::db::connection::app_data_dir;
use crate::error::Result;

/// Returns the current UTC timestamp formatted as RFC3339.
pub fn now_string() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_string())
}

/// Returns the backup directory, creating it when necessary.
pub fn backup_dir() -> Result<PathBuf> {
    let dir = app_data_dir()?.join("backups");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Returns a safe backup file path for a reason label.
pub fn backup_file_path(reason: &str) -> Result<PathBuf> {
    let label = sanitize_backup_label(reason);
    let stamp = backup_timestamp_slug();
    Ok(backup_dir()?.join(format!("my2fauth-{stamp}-{label}.sqlite3")))
}

/// Creates and returns a dedicated multi-format backup folder for a reason label.
pub fn backup_bundle_dir(reason: &str) -> Result<PathBuf> {
    let label = sanitize_backup_label(reason);
    let stamp = backup_timestamp_slug();
    let dir = backup_dir()?.join(format!("my2fauth-{stamp}-{label}"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn sanitize_backup_label(reason: &str) -> String {
    let sanitized: String = reason
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .collect();
    if sanitized.is_empty() {
        "manual".to_string()
    } else {
        sanitized
    }
}

fn backup_timestamp_slug() -> String {
    now_string()
        .replace(':', "")
        .replace('-', "")
        .replace('.', "_")
}
