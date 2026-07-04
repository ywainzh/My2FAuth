//! Settings and profile repository.

use rusqlite::{params, Connection, OptionalExtension};

use crate::crypto::kdf::{hash_password, verify_password};
use crate::desktop::paths::now_string;
use crate::domain::settings::{AppSettings, AppStatus, SessionState};
use crate::error::{AppError, Result};

/// Returns whether a profile has been initialized.
pub fn profile_exists(conn: &Connection) -> Result<bool> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM profile WHERE id = 1", [], |row| {
        row.get(0)
    })?;
    Ok(count > 0)
}

/// Creates the single local profile.
pub fn setup_profile(conn: &Connection, password: &str, display_name: &str) -> Result<SessionState> {
    if profile_exists(conn)? {
        return Err(AppError::Validation("profile already exists".to_string()));
    }
    let hash = hash_password(password)?;
    let now = now_string();
    conn.execute(
        "INSERT INTO profile(id, display_name, password_hash, created_at, updated_at)
         VALUES (1, ?1, ?2, ?3, ?4)",
        params![display_name.trim(), hash, now, now],
    )?;
    Ok(SessionState {
        initialized: true,
        locked: false,
        encryption_enabled: encryption_enabled(conn)?,
        display_name: display_name.trim().to_string(),
    })
}

/// Verifies a profile password.
pub fn verify_profile_password(conn: &Connection, password: &str) -> Result<String> {
    let row = conn
        .query_row(
            "SELECT display_name, password_hash FROM profile WHERE id = 1",
            [],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::Authentication("profile is not initialized".to_string()))?;
    if verify_password(password, &row.1)? {
        Ok(row.0)
    } else {
        Err(AppError::Authentication("wrong password".to_string()))
    }
}

/// Changes the profile password hash after validating the old password.
pub fn change_profile_password(conn: &Connection, old_password: &str, new_password: &str) -> Result<()> {
    verify_profile_password(conn, old_password)?;
    let new_hash = hash_password(new_password)?;
    conn.execute(
        "UPDATE profile SET password_hash = ?1, updated_at = ?2 WHERE id = 1",
        params![new_hash, now_string()],
    )?;
    Ok(())
}

/// Returns the app status used before unlock.
pub fn app_status(conn: &Connection, has_dek: bool) -> Result<AppStatus> {
    let initialized = profile_exists(conn)?;
    let encryption_enabled = encryption_enabled(conn)?;
    let account_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))?;
    Ok(AppStatus {
        initialized,
        locked: initialized && encryption_enabled && !has_dek,
        encryption_enabled,
        account_count,
    })
}

/// Returns true when encryption at rest is enabled.
pub fn encryption_enabled(conn: &Connection) -> Result<bool> {
    let value: Option<i64> = conn
        .query_row(
            "SELECT enabled FROM crypto_keys WHERE enabled = 1 ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.unwrap_or(0) == 1)
}

/// Loads application settings, filling missing keys with defaults.
pub fn get_settings(conn: &Connection) -> Result<AppSettings> {
    let default = AppSettings::default();
    let mut settings = default.clone();
    let mut stmt = conn.prepare("SELECT key, value_json FROM settings")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    for row in rows {
        let (key, json) = row?;
        apply_setting(&mut settings, &key, &json)?;
    }
    Ok(settings)
}

/// Persists application settings.
pub fn update_settings(conn: &Connection, settings: &AppSettings) -> Result<AppSettings> {
    set_json(conn, "showOtpAsDots", &settings.show_otp_as_dots)?;
    set_json(conn, "showNextOtp", &settings.show_next_otp)?;
    set_json(conn, "clearSearchOnCopy", &settings.clear_search_on_copy)?;
    set_json(conn, "minimizeToTray", &settings.minimize_to_tray)?;
    set_json(conn, "backupBeforeChanges", &settings.backup_before_changes)?;
    set_json(conn, "backupRetention", &settings.backup_retention)?;
    set_json(conn, "theme", &settings.theme)?;
    get_settings(conn)
}

fn set_json<T: serde::Serialize>(conn: &Connection, key: &str, value: &T) -> Result<()> {
    conn.execute(
        "INSERT INTO settings(key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, serde_json::to_string(value)?, now_string()],
    )?;
    Ok(())
}

fn apply_setting(settings: &mut AppSettings, key: &str, json: &str) -> Result<()> {
    match key {
        "showOtpAsDots" => settings.show_otp_as_dots = serde_json::from_str(json)?,
        "showNextOtp" => settings.show_next_otp = serde_json::from_str(json)?,
        "clearSearchOnCopy" => settings.clear_search_on_copy = serde_json::from_str(json)?,
        "minimizeToTray" => settings.minimize_to_tray = serde_json::from_str(json)?,
        "backupBeforeChanges" => settings.backup_before_changes = serde_json::from_str(json)?,
        "backupRetention" => settings.backup_retention = serde_json::from_str(json)?,
        "theme" => settings.theme = serde_json::from_str(json)?,
        _ => {}
    }
    Ok(())
}
