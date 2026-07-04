//! Settings and status DTOs.

use serde::{Deserialize, Serialize};

/// Application initialization and lock status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    /// Whether a local profile exists.
    pub initialized: bool,
    /// Whether the app is locked.
    pub locked: bool,
    /// Whether encryption at rest is enabled.
    pub encryption_enabled: bool,
    /// Number of stored accounts.
    pub account_count: i64,
}

/// Session state returned after setup or unlock.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionState {
    /// Whether a local profile exists.
    pub initialized: bool,
    /// Whether the app is locked.
    pub locked: bool,
    /// Whether encryption at rest is enabled.
    pub encryption_enabled: bool,
    /// Display name configured for the profile.
    pub display_name: String,
}

/// User-editable settings stored locally.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Whether OTP codes are masked by default.
    pub show_otp_as_dots: bool,
    /// Whether next TOTP code is shown.
    pub show_next_otp: bool,
    /// Whether copied OTP clears search.
    pub clear_search_on_copy: bool,
    /// Whether app should minimize to tray.
    pub minimize_to_tray: bool,
    /// Whether backups run before risky operations.
    pub backup_before_changes: bool,
    /// Maximum retained automatic backups.
    pub backup_retention: u32,
    /// UI theme.
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_otp_as_dots: false,
            show_next_otp: true,
            clear_search_on_copy: false,
            minimize_to_tray: true,
            backup_before_changes: true,
            backup_retention: 10,
            theme: "system".to_string(),
        }
    }
}

/// Encryption status response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncryptionStatus {
    /// Whether encryption at rest is enabled.
    pub enabled: bool,
}
