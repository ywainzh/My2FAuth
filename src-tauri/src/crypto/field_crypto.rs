//! Field-level encryption helpers used by repositories.

use crate::crypto::aead;
use crate::error::{AppError, Result};

/// Encrypts a UTF-8 database field with stable AAD.
pub fn encrypt_field(
    dek: &[u8],
    table: &str,
    row_id: i64,
    field: &str,
    value: &str,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let aad = aad(table, row_id, field);
    aead::encrypt(dek, value.as_bytes(), aad.as_bytes())
}

/// Decrypts a UTF-8 database field with stable AAD.
pub fn decrypt_field(
    dek: &[u8],
    table: &str,
    row_id: i64,
    field: &str,
    ciphertext: &[u8],
    nonce: &[u8],
) -> Result<String> {
    let aad = aad(table, row_id, field);
    let bytes = aead::decrypt(dek, ciphertext, nonce, aad.as_bytes())?;
    String::from_utf8(bytes).map_err(|error| AppError::Crypto(format!("invalid UTF-8: {error}")))
}

/// Builds associated data for field encryption.
pub fn aad(table: &str, row_id: i64, field: &str) -> String {
    format!("{table}:{row_id}:{field}:v1")
}
