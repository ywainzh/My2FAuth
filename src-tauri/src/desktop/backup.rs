//! Local SQLite backup creation and metadata recording.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use crate::db::connection::database_path;
use crate::db::models::BackupRow;
use crate::desktop::paths::{backup_dir, backup_file_path, now_string};
use crate::error::{desktop_error, Result};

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

/// Opens the backup directory in the OS file manager, selecting the specified backup file when valid.
pub fn open_backup_dir(target_path: Option<&str>) -> Result<()> {
    let dir = backup_dir()?;
    let (dir_to_open, file_to_select) = resolve_backup_open_target(&dir, target_path);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        let mut cmd = Command::new("explorer.exe");
        if let Some(file) = file_to_select {
            let clean = normalize_windows_path(&file).replace('"', "");
            cmd.raw_arg(format!("/select,\"{clean}\""));
        } else {
            let clean = normalize_windows_path(&dir_to_open);
            cmd.arg(clean);
        }
        cmd.spawn().map_err(desktop_error)?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let mut cmd = Command::new("open");
        if let Some(file) = file_to_select {
            cmd.arg("-R").arg(file);
        } else {
            cmd.arg(dir_to_open);
        }
        cmd.spawn().map_err(desktop_error)?;
        Ok(())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = file_to_select;
        Command::new("xdg-open")
            .arg(dir_to_open)
            .spawn()
            .map_err(desktop_error)?;
        Ok(())
    }
}

fn resolve_backup_open_target(base_dir: &Path, target_path: Option<&str>) -> (PathBuf, Option<PathBuf>) {
    let canonical_dir = fs::canonicalize(base_dir).unwrap_or_else(|_| base_dir.to_path_buf());
    if let Some(raw) = target_path.map(str::trim).filter(|value| !value.is_empty()) {
        let candidate = PathBuf::from(raw);
        if candidate.is_file() {
            if let Ok(canonical_file) = fs::canonicalize(&candidate) {
                if canonical_file.starts_with(&canonical_dir) {
                    return (canonical_dir, Some(canonical_file));
                }
            }
        }
    }
    (canonical_dir, None)
}

#[cfg(any(target_os = "windows", test))]
fn normalize_windows_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        stripped.to_string()
    } else {
        raw.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn resolves_existing_file_inside_backup_dir() {
        let dir = tempdir().unwrap();
        let backup_file = dir.path().join("my2fauth-manual.sqlite3");
        fs::write(&backup_file, b"sqlite").unwrap();

        let (resolved_dir, selected_file) =
            resolve_backup_open_target(dir.path(), backup_file.to_str());
        assert_eq!(resolved_dir, fs::canonicalize(dir.path()).unwrap());
        assert_eq!(selected_file, Some(fs::canonicalize(&backup_file).unwrap()));
    }

    #[test]
    fn falls_back_to_backup_dir_for_missing_or_outside_files() {
        let backup_root = tempdir().unwrap();
        let outside_root = tempdir().unwrap();
        let outside_file = outside_root.path().join("other.sqlite3");
        fs::write(&outside_file, b"other").unwrap();

        let (dir_for_outside, file_for_outside) =
            resolve_backup_open_target(backup_root.path(), outside_file.to_str());
        assert_eq!(dir_for_outside, fs::canonicalize(backup_root.path()).unwrap());
        assert_eq!(file_for_outside, None);

        let missing = backup_root.path().join("missing.sqlite3");
        let (_, file_for_missing) = resolve_backup_open_target(backup_root.path(), missing.to_str());
        assert_eq!(file_for_missing, None);

        let (_, file_for_none) = resolve_backup_open_target(backup_root.path(), None);
        assert_eq!(file_for_none, None);
    }

    #[test]
    fn normalizes_windows_extended_paths() {
        assert_eq!(
            normalize_windows_path(Path::new(r"\\?\C:\Users\demo\backups\a.sqlite3")),
            r"C:\Users\demo\backups\a.sqlite3"
        );
        assert_eq!(
            normalize_windows_path(Path::new(r"\\?\UNC\server\share\backups")),
            r"\\server\share\backups"
        );
    }
}
