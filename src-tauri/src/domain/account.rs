//! Account domain types and validation helpers.

use serde::{Deserialize, Serialize};

/// Supported OTP account types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OtpType {
    /// Time-based one-time password.
    Totp,
    /// Counter-based one-time password.
    Hotp,
    /// Steam Guard flavored TOTP.
    Steam,
}

impl OtpType {
    /// Returns the database string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Totp => "totp",
            Self::Hotp => "hotp",
            Self::Steam => "steam",
        }
    }

    /// Parses an OTP type from a database or URI string.
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "totp" => Some(Self::Totp),
            "hotp" => Some(Self::Hotp),
            "steam" | "steamtotp" => Some(Self::Steam),
            _ => None,
        }
    }
}

/// Supported HMAC algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OtpAlgorithm {
    /// HMAC-SHA1.
    Sha1,
    /// HMAC-SHA256.
    Sha256,
    /// HMAC-SHA512.
    Sha512,
    /// HMAC-MD5 placeholder for import compatibility; generation is not supported.
    Md5,
}

impl OtpAlgorithm {
    /// Returns the database string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
            Self::Sha512 => "sha512",
            Self::Md5 => "md5",
        }
    }

    /// Parses an algorithm string and defaults empty values to SHA1.
    pub fn parse_or_default(value: Option<&str>) -> Self {
        match value.unwrap_or("sha1").to_ascii_lowercase().as_str() {
            "sha256" => Self::Sha256,
            "sha512" => Self::Sha512,
            "md5" => Self::Md5,
            _ => Self::Sha1,
        }
    }
}

/// QR payload format used when transferring an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountQrFormat {
    /// Google Authenticator migration protobuf payload.
    GoogleMigration,
    /// Standards-oriented otpauth URI payload.
    OtpAuth,
}

/// Rendered QR image returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountQrResult {
    /// SVG image encoded as a data URL.
    pub data_url: String,
    /// Payload format represented by the QR image.
    pub format: AccountQrFormat,
}

/// Account data supplied when creating or updating an account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountUpsert {
    /// Service or issuer display name.
    pub service: String,
    /// Account label.
    pub account_name: String,
    /// OTP type.
    pub otp_type: OtpType,
    /// Base32 secret.
    pub secret: String,
    /// HMAC algorithm.
    pub algorithm: OtpAlgorithm,
    /// Number of digits for standard OTP.
    pub digits: u32,
    /// TOTP period in seconds.
    pub period: Option<u32>,
    /// HOTP counter.
    pub counter: Option<u64>,
    /// Assigned group ids.
    pub group_ids: Vec<i64>,
    /// Optional icon id.
    pub icon_id: Option<i64>,
}

/// Full account details returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDetail {
    /// Account primary key.
    pub id: i64,
    /// Service or issuer display name.
    pub service: String,
    /// Account label.
    pub account_name: String,
    /// OTP type.
    pub otp_type: OtpType,
    /// HMAC algorithm.
    pub algorithm: OtpAlgorithm,
    /// Number of digits for standard OTP.
    pub digits: u32,
    /// TOTP period in seconds.
    pub period: Option<u32>,
    /// HOTP counter.
    pub counter: Option<u64>,
    /// Optional secret shown only when requested.
    pub secret: Option<String>,
    /// Optional generated otpauth URI shown only when requested.
    pub uri: Option<String>,
    /// Assigned group ids.
    pub group_ids: Vec<i64>,
    /// Optional icon id.
    pub icon_id: Option<i64>,
    /// Stable manual order.
    pub order_index: i64,
    /// Creation timestamp.
    pub created_at: String,
    /// Update timestamp.
    pub updated_at: String,
}

/// Compact account view used by lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    /// Account primary key.
    pub id: i64,
    /// Service or issuer display name.
    pub service: String,
    /// Account label.
    pub account_name: String,
    /// OTP type.
    pub otp_type: OtpType,
    /// HMAC algorithm.
    pub algorithm: OtpAlgorithm,
    /// Number of digits for standard OTP.
    pub digits: u32,
    /// TOTP period in seconds.
    pub period: Option<u32>,
    /// Assigned group ids.
    pub group_ids: Vec<i64>,
    /// Optional icon id.
    pub icon_id: Option<i64>,
    /// Stable manual order.
    pub order_index: i64,
    /// Optional current code.
    pub otp: Option<OtpCode>,
}

/// OTP code response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OtpCode {
    /// Account id when the code was generated from a persisted account.
    pub account_id: Option<i64>,
    /// OTP type.
    pub otp_type: OtpType,
    /// Current OTP code.
    pub code: String,
    /// Unix timestamp used to generate the code.
    pub generated_at: i64,
    /// Seconds until the current code expires.
    pub expires_in: Option<u32>,
    /// Next TOTP code, when useful for display.
    pub next_code: Option<String>,
    /// New HOTP counter after generation.
    pub counter: Option<u64>,
}

/// Secret reveal response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealedSecret {
    /// Base32 secret.
    pub secret: String,
    /// Current otpauth URI.
    pub uri: String,
}

/// Parsed account draft produced from an otpauth URI or import payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDraft {
    /// Service or issuer display name.
    pub service: String,
    /// Account label.
    pub account_name: String,
    /// OTP type.
    pub otp_type: OtpType,
    /// Base32 secret.
    pub secret: String,
    /// HMAC algorithm.
    pub algorithm: OtpAlgorithm,
    /// Number of digits for standard OTP.
    pub digits: u32,
    /// TOTP period in seconds.
    pub period: Option<u32>,
    /// HOTP counter.
    pub counter: Option<u64>,
    /// Original or reconstructed otpauth URI.
    pub uri: Option<String>,
    /// Optional icon data MIME type.
    pub icon_mime: Option<String>,
    /// Optional icon data encoded as Base64.
    pub icon_data: Option<String>,
}

impl AccountDraft {
    /// Converts this draft to an account upsert payload without groups.
    pub fn into_upsert(self) -> AccountUpsert {
        AccountUpsert {
            service: self.service,
            account_name: self.account_name,
            otp_type: self.otp_type,
            secret: self.secret,
            algorithm: self.algorithm,
            digits: self.digits,
            period: self.period,
            counter: self.counter,
            group_ids: Vec::new(),
            icon_id: None,
        }
    }
}
