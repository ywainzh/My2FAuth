//! Application-wide error types and command result serialization.

use thiserror::Error;

/// Convenient result alias used by backend modules.
pub type Result<T> = std::result::Result<T, AppError>;

/// Structured errors raised by the My2FAuth backend.
#[derive(Debug, Error)]
pub enum AppError {
    /// A database operation failed.
    #[error("数据库错误：{0}")]
    Database(#[from] rusqlite::Error),
    /// A filesystem operation failed.
    #[error("文件系统错误：{0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization or parsing failed.
    #[error("JSON 错误：{0}")]
    Json(#[from] serde_json::Error),
    /// URL parsing failed.
    #[error("URL 错误：{0}")]
    Url(#[from] url::ParseError),
    /// A Base64 payload could not be decoded.
    #[error("Base64 错误：{0}")]
    Base64(#[from] base64::DecodeError),
    /// A protobuf payload could not be decoded.
    #[error("Protobuf 错误：{0}")]
    Protobuf(#[from] prost::DecodeError),
    /// A required item was not found.
    #[error("未找到：{0}")]
    NotFound(String),
    /// User input failed validation.
    #[error("校验失败：{0}")]
    Validation(String),
    /// Authentication or unlock failed.
    #[error("认证失败：{0}")]
    Authentication(String),
    /// Encryption or decryption failed.
    #[error("加密错误：{0}")]
    Crypto(String),
    /// OTP parameters are invalid or unsupported.
    #[error("OTP 错误：{0}")]
    Otp(String),
    /// Import payload cannot be recognized or parsed.
    #[error("导入失败：{0}")]
    Import(String),
    /// Export could not be completed.
    #[error("导出失败：{0}")]
    Export(String),
    /// Desktop integration failed.
    #[error("桌面集成错误：{0}")]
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
