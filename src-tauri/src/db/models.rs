//! Database row models used by repositories.

use serde::{Deserialize, Serialize};

/// Stored account row with encrypted and plain fields.
#[derive(Debug, Clone)]
pub struct AccountRow {
    /// Account primary key.
    pub id: i64,
    /// OTP type: totp, hotp, or steam.
    pub otp_type: String,
    /// Service or issuer name.
    pub service: String,
    /// Account label.
    pub account_name: String,
    /// HMAC algorithm name.
    pub algorithm: String,
    /// OTP digit count.
    pub digits: u32,
    /// TOTP period in seconds.
    pub period: Option<u32>,
    /// HOTP counter.
    pub counter: Option<u64>,
    /// Plain Base32 secret when encryption is disabled.
    pub secret_plain: Option<String>,
    /// Encrypted secret bytes when encryption is enabled.
    pub secret_cipher: Option<Vec<u8>>,
    /// Secret encryption nonce.
    pub secret_nonce: Option<Vec<u8>>,
    /// Plain otpauth URI when encryption is disabled.
    pub legacy_uri_plain: Option<String>,
    /// Encrypted otpauth URI when encryption is enabled.
    pub legacy_uri_cipher: Option<Vec<u8>>,
    /// Legacy URI encryption nonce.
    pub legacy_uri_nonce: Option<Vec<u8>>,
    /// Optional icon id.
    pub icon_id: Option<i64>,
    /// Stable manual order.
    pub order_index: i64,
    /// Creation timestamp.
    pub created_at: String,
    /// Update timestamp.
    pub updated_at: String,
}

/// Stored group row.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRow {
    /// Group primary key.
    pub id: i64,
    /// Display name.
    pub name: String,
    /// UI color as a hex string.
    pub color: String,
    /// Stable manual order.
    pub order_index: i64,
    /// Whether this group is shown as a chip.
    pub show_in_chips: bool,
    /// Creation timestamp.
    pub created_at: String,
    /// Update timestamp.
    pub updated_at: String,
}

/// Stored crypto key metadata.
#[derive(Debug, Clone)]
pub struct CryptoKeyRow {
    /// Key id.
    pub id: i64,
    /// KDF algorithm identifier.
    pub kdf_algorithm: String,
    /// JSON encoded KDF parameters.
    pub kdf_params_json: String,
    /// KDF salt.
    pub salt: Vec<u8>,
    /// Wrapped data encryption key.
    pub dek_cipher: Vec<u8>,
    /// Wrapped DEK nonce.
    pub dek_nonce: Vec<u8>,
    /// Whether this key is currently enabled.
    pub enabled: bool,
}

/// Backup metadata row.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRow {
    /// Backup id.
    pub id: i64,
    /// Absolute backup file path.
    pub path: String,
    /// SHA-256 digest of the backup file.
    pub sha256: String,
    /// Reason used when creating the backup.
    pub reason: String,
    /// Creation timestamp.
    pub created_at: String,
}
