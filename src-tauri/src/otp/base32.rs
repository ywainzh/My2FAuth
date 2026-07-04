//! Base32 helpers for OTP secrets.

use data_encoding::BASE32;

use crate::error::{AppError, Result};

/// Decodes a Base32 OTP secret after normalizing case, spaces, and padding.
pub fn decode_secret(secret: &str) -> Result<Vec<u8>> {
    let normalized = normalize_secret(secret);
    BASE32
        .decode(normalized.as_bytes())
        .map_err(|error| AppError::Otp(format!("invalid Base32 secret: {error}")))
}

/// Encodes raw bytes to uppercase Base32 without trimming padding.
pub fn encode_secret(bytes: &[u8]) -> String {
    BASE32.encode(bytes)
}

/// Normalizes a user-provided Base32 secret for decoding and storage.
pub fn normalize_secret(secret: &str) -> String {
    let mut value: String = secret
        .chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '-')
        .collect::<String>()
        .to_ascii_uppercase();
    let remainder = value.len() % 8;
    if remainder != 0 {
        value.extend(std::iter::repeat('=').take(8 - remainder));
    }
    value
}
