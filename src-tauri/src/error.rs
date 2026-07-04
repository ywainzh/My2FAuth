//! Application-wide error types and command result serialization.

use thiserror::Error;

/// Convenient result alias used by backend modules.
pub type Result<T> = std::result::Result<T, AppError>;

/// Structured errors raised by the My2FAuth backend.
#[derive(Debug, Error)]
pub enum AppError {
    /// A database operation failed.
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    /// A filesystem operation failed.
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization or parsing failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    /// URL parsing failed.
    #[error("url error: {0}")]
    Url(#[from] url::ParseError),
    /// A Base64 payload could not be decoded.
    #[error("base64 error: {0}")]
    Base64(#[from] base64::DecodeError),
    /// A protobuf payload could not be decoded.
    #[error("protobuf error: {0}")]
    Protobuf(#[from] prost::DecodeError),
    /// A required item was not found.
    #[error("not found: {0}")]
    NotFound(String),
    /// User input failed validation.
    #[error("validation error: {0}")]
    Validation(String),
    /// Authentication or unlock failed.
    #[error("authentication failed: {0}")]
    Authentication(String),
    /// Encryption or decryption failed.
    #[error("crypto error: {0}")]
    Crypto(String),
    /// OTP parameters are invalid or unsupported.
    #[error("otp error: {0}")]
    Otp(String),
    /// Import payload cannot be recognized or parsed.
    #[error("import error: {0}")]
    Import(String),
    /// Export could not be completed.
    #[error("export error: {0}")]
    Export(String),
    /// Desktop integration failed.
    #[error("desktop error: {0}")]
    Desktop(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Converts any displayable error into a desktop integration error.
pub fn desktop_error(error: impl std::fmt::Display) -> AppError {
    AppError::Desktop(error.to_string())
}
