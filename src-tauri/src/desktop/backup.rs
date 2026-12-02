//! Local multi-format backup bundle creation, status inspection, and metadata recording.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::db::connection::database_path;
use crate::db::models::BackupRow;
use crate::db::repositories::accounts;
use crate::desktop::paths::{backup_bundle_dir, backup_dir, now_string};
use crate::error::{desktop_error, Result};
use crate::import_export::exporters;
use crate::qr;

/// Summary of whether current vault data is covered by an up-to-date local backup.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupStatus {
    /// Whether the latest backup exists on disk and covers all current account updates.
    pub has_up_to_date_backup: bool,
    /// Machine-readable reason when a new backup is recommended (`never`, `missing`, `outdated`).
    pub reason: Option<String>,
    /// Latest recorded backup metadata, if any.
    pub latest_backup: Option<BackupRow>,
    /// Current number of accounts stored in the vault.
    pub account_count: i64,
}

/// Creates a multi-format local backup folder (SQLite + JSON + Google Authenticator QR PNGs)
/// and records its metadata.
pub fn create_backup(conn: &Connection, dek: Option<&[u8]>, reason: &str) -> Result<BackupRow> {
    let source = database_path()?;
    let bundle_dir = backup_bundle_dir(reason)?;
    create_backup_in_dir(conn, dek, &source, &bundle_dir, reason)
}

fn create_backup_in_dir(
    conn: &Connection,
    dek: Option<&[u8]>,
    source_db: &Path,
    bundle_dir: &Path,
    reason: &str,
) -> Result<BackupRow> {
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
    fs::create_dir_all(bundle_dir)?;

    let sqlite_dest = bundle_dir.join("my2fauth.sqlite3");
    fs::copy(source_db, &sqlite_dest)?;
    let digest = sha256_file(&sqlite_dest)?;

    let summaries = accounts::list_accounts(conn, None, None)?;
    let mut details = Vec::with_capacity(summaries.len());
    for summary in summaries {
        details.push(accounts::get_account(conn, summary.id, true, dek)?);
    }

    let json_payload = exporters::twofauth_json::export(&details)?;
    fs::write(bundle_dir.join("accounts.json"), json_payload)?;

    let qr_dir = bundle_dir.join("google-authenticator-qr");
    fs::create_dir_all(&qr_dir)?;
    let qr_export = exporters::google_migration::export_batches(&details);
    let mut qr_files = Vec::with_capacity(qr_export.uris.len());
    for (idx, uri) in qr_export.uris.iter().enumerate() {
        let filename = format!("google-auth-batch-{}.png", idx + 1);
        let png_bytes = qr::encoder::encode_png(uri)?;
        fs::write(qr_dir.join(&filename), png_bytes)?;
        qr_files.push(format!("google-authenticator-qr/{filename}"));
    }
    if !qr_export.skipped.is_empty() {
        let mut lines = vec![
            "以下账户因 Google Authenticator 迁移格式限制未能生成谷歌二维码（已完整保存在 my2fauth.sqlite3 与 accounts.json 中）："
                .to_string(),
            String::new(),
        ];
        for (label, skip_reason) in &qr_export.skipped {
            lines.push(format!("- {label}: {skip_reason}"));
        }
        fs::write(qr_dir.join("skipped.txt"), lines.join("\n"))?;
    }

    let now = now_string();
    let manifest = serde_json::json!({
        "app": "My2FAuth",
        "createdAt": now,
        "reason": reason,
        "accountCount": details.len(),
        "formats": {
            "sqlite": "my2fauth.sqlite3",
            "json": "accounts.json",
            "googleAuthenticatorQr": {
                "exportedCount": qr_export.exported_count,
                "files": qr_files,
                "skippedCount": qr_export.skipped.len()
            }
        }
    });
    fs::write(
        bundle_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;

    let bundle_path = bundle_dir.to_string_lossy().to_string();
    conn.execute(
        "INSERT INTO backups(path, sha256, reason, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![bundle_path, digest, reason, now],
    )?;
    let id = conn.last_insert_rowid();
    Ok(BackupRow {
        id,
        path: bundle_path,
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

/// Checks whether current account data is covered by an existing, up-to-date backup.
pub fn get_backup_status(conn: &Connection) -> Result<BackupStatus> {
    let account_count = accounts::count_accounts(conn)?;
    let latest_backup = conn
        .query_row(
            "SELECT id, path, sha256, reason, created_at FROM backups ORDER BY created_at DESC, id DESC LIMIT 1",
            [],
            |row| {
                Ok(BackupRow {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    sha256: row.get(2)?,
                    reason: row.get(3)?,
                    created_at: row.get(4)?,
                })
            },
        )
        .optional()?;

    let Some(latest) = latest_backup else {
        return Ok(BackupStatus {
            has_up_to_date_backup: false,
            reason: Some("never".to_string()),
            latest_backup: None,
            account_count,
        });
    };

    if !Path::new(&latest.path).exists() {
        return Ok(BackupStatus {
            has_up_to_date_backup: false,
            reason: Some("missing".to_string()),
            latest_backup: Some(latest),
            account_count,
        });
    }

    let latest_account_change: Option<String> = conn
        .query_row("SELECT MAX(updated_at) FROM accounts", [], |row| row.get(0))
        .optional()?
        .flatten();

    if let Some(changed_at) = latest_account_change {
        if normalize_rfc3339_utc(&changed_at) > normalize_rfc3339_utc(&latest.created_at) {
            return Ok(BackupStatus {
                has_up_to_date_backup: false,
                reason: Some("outdated".to_string()),
                latest_backup: Some(latest),
                account_count,
            });
        }
    }

    Ok(BackupStatus {
        has_up_to_date_backup: true,
        reason: None,
        latest_backup: Some(latest),
        account_count,
    })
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

/// Opens the backup directory (or specific backup bundle folder) in the OS file manager.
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

fn resolve_backup_open_target(
    base_dir: &Path,
    target_path: Option<&str>,
) -> (PathBuf, Option<PathBuf>) {
    let canonical_dir = fs::canonicalize(base_dir).unwrap_or_else(|_| base_dir.to_path_buf());
    if let Some(raw) = target_path.map(str::trim).filter(|value| !value.is_empty()) {
        let candidate = PathBuf::from(raw);
        if let Ok(canonical_target) = fs::canonicalize(&candidate) {
            if canonical_target.starts_with(&canonical_dir) {
                if canonical_target.is_dir() {
                    return (canonical_target, None);
                }
                if canonical_target.is_file() {
                    return (canonical_dir, Some(canonical_target));
                }
            }
        }
    }
    (canonical_dir, None)
}

fn normalize_rfc3339_utc(timestamp: &str) -> String {
    let trimmed = timestamp.trim();
    let Some(without_z) = trimmed.strip_suffix('Z') else {
        return trimmed.to_string();
    };
    if let Some((base, frac)) = without_z.split_once('.') {
        let mut padded = frac
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .take(9)
            .collect::<String>();
        while padded.len() < 9 {
            padded.push('0');
        }
        format!("{base}.{padded}Z")
    } else {
        format!("{without_z}.000000000Z")
    }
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
    use crate::db::migrations::run_migrations;
    use crate::domain::account::{AccountUpsert, OtpAlgorithm, OtpType};
    use crate::domain::import::{ImportInput, ImportOptions};
    use crate::import_export::registry;
    use tempfile::tempdir;

    const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";

    #[test]
    fn resolves_existing_file_and_bundle_dir_inside_backup_dir() {
        let dir = tempdir().unwrap();
        let backup_file = dir.path().join("my2fauth-manual.sqlite3");
        fs::write(&backup_file, b"sqlite").unwrap();

        let (resolved_dir, selected_file) =
            resolve_backup_open_target(dir.path(), backup_file.to_str());
        assert_eq!(resolved_dir, fs::canonicalize(dir.path()).unwrap());
        assert_eq!(selected_file, Some(fs::canonicalize(&backup_file).unwrap()));

        let bundle = dir.path().join("my2fauth-20261202-manual");
        fs::create_dir_all(&bundle).unwrap();
        let (resolved_bundle, selected_for_bundle) =
            resolve_backup_open_target(dir.path(), bundle.to_str());
        assert_eq!(resolved_bundle, fs::canonicalize(&bundle).unwrap());
        assert_eq!(selected_for_bundle, None);
    }

    #[test]
    fn falls_back_to_backup_dir_for_missing_or_outside_files() {
        let backup_root = tempdir().unwrap();
        let outside_root = tempdir().unwrap();
        let outside_file = outside_root.path().join("other.sqlite3");
        fs::write(&outside_file, b"other").unwrap();

        let (dir_for_outside, file_for_outside) =
            resolve_backup_open_target(backup_root.path(), outside_file.to_str());
        assert_eq!(
            dir_for_outside,
            fs::canonicalize(backup_root.path()).unwrap()
        );
        assert_eq!(file_for_outside, None);

        let missing = backup_root.path().join("missing.sqlite3");
        let (_, file_for_missing) =
            resolve_backup_open_target(backup_root.path(), missing.to_str());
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

    #[test]
    fn multi_format_backup_creates_sqlite_json_and_scannable_google_qr() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("my2fauth.sqlite3");
        let mut conn = Connection::open(&db_path).unwrap();
        run_migrations(&conn).unwrap();

        accounts::create_account(
            &mut conn,
            &AccountUpsert {
                service: "GitHub".to_string(),
                account_name: "demo@example.com".to_string(),
                otp_type: OtpType::Totp,
                secret: TEST_SECRET.to_string(),
                algorithm: OtpAlgorithm::Sha1,
                digits: 6,
                period: Some(30),
                counter: None,
                group_ids: Vec::new(),
                icon_id: None,
            },
            None,
        )
        .unwrap();

        let bundle_dir = dir.path().join("my2fauth-test-manual");
        let row = create_backup_in_dir(&conn, None, &db_path, &bundle_dir, "manual").unwrap();
        assert_eq!(row.path, bundle_dir.to_string_lossy());
        assert!(bundle_dir.join("my2fauth.sqlite3").is_file());
        assert!(bundle_dir.join("accounts.json").is_file());
        assert!(bundle_dir.join("manifest.json").is_file());

        let qr_file = bundle_dir
            .join("google-authenticator-qr")
            .join("google-auth-batch-1.png");
        assert!(qr_file.is_file());

        let preview = registry::parse_import(
            &ImportInput {
                path: Some(qr_file.to_string_lossy().to_string()),
                payload: None,
            },
            &ImportOptions::default(),
        )
        .unwrap();
        assert_eq!(preview.items.len(), 1);
        let parsed = preview.items[0].account.as_ref().unwrap();
        assert_eq!(parsed.service, "GitHub");
        assert_eq!(parsed.account_name, "demo@example.com");
        assert_eq!(parsed.secret, TEST_SECRET);
    }

    #[test]
    fn backup_status_detects_never_up_to_date_outdated_and_missing() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("my2fauth.sqlite3");
        let mut conn = Connection::open(&db_path).unwrap();
        run_migrations(&conn).unwrap();

        accounts::create_account(
            &mut conn,
            &AccountUpsert {
                service: "Google".to_string(),
                account_name: "user@example.com".to_string(),
                otp_type: OtpType::Totp,
                secret: TEST_SECRET.to_string(),
                algorithm: OtpAlgorithm::Sha1,
                digits: 6,
                period: Some(30),
                counter: None,
                group_ids: Vec::new(),
                icon_id: None,
            },
            None,
        )
        .unwrap();

        let status = get_backup_status(&conn).unwrap();
        assert!(!status.has_up_to_date_backup);
        assert_eq!(status.reason.as_deref(), Some("never"));

        let bundle_dir = dir.path().join("backup-1");
        create_backup_in_dir(&conn, None, &db_path, &bundle_dir, "manual").unwrap();
        let status = get_backup_status(&conn).unwrap();
        assert!(status.has_up_to_date_backup);
        assert_eq!(status.reason, None);

        conn.execute(
            "UPDATE accounts SET updated_at = '2099-01-01T00:00:00Z'",
            [],
        )
        .unwrap();
        let status = get_backup_status(&conn).unwrap();
        assert!(!status.has_up_to_date_backup);
        assert_eq!(status.reason.as_deref(), Some("outdated"));

        fs::remove_dir_all(&bundle_dir).unwrap();
        let status = get_backup_status(&conn).unwrap();
        assert!(!status.has_up_to_date_backup);
        assert_eq!(status.reason.as_deref(), Some("missing"));
    }
}
