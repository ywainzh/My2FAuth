//! Data encryption key wrapping and unwrapping helpers.

use rand::RngCore;

use crate::crypto::aead;
use crate::crypto::kdf::{derive_key, random_salt, KdfParams};
use crate::db::models::CryptoKeyRow;
use crate::error::Result;

const DEK_AAD: &[u8] = b"vaultick:dek:v1";

/// Creates a new DEK and wraps it with a password-derived KEK.
pub fn create_wrapped_dek(password: &str) -> Result<(Vec<u8>, CryptoKeyMaterial)> {
    let dek = aead::random_dek();
    let salt = random_salt();
    let params = KdfParams::default();
    let kek = derive_key(password, &salt, &params)?;
    let (dek_cipher, dek_nonce) = aead::encrypt(&kek, &dek, DEK_AAD)?;
    Ok((
        dek,
        CryptoKeyMaterial {
            kdf_algorithm: "argon2id".to_string(),
            kdf_params_json: serde_json::to_string(&params)?,
            salt,
            dek_cipher,
            dek_nonce,
        },
    ))
}

/// Unwraps a stored DEK using the supplied password.
pub fn unwrap_dek(password: &str, row: &CryptoKeyRow) -> Result<Vec<u8>> {
    let params: KdfParams = serde_json::from_str(&row.kdf_params_json)?;
    let kek = derive_key(password, &row.salt, &params)?;
    aead::decrypt(&kek, &row.dek_cipher, &row.dek_nonce, DEK_AAD)
        // Existing encrypted databases retain the original authenticated label.
        .or_else(|_| aead::decrypt(&kek, &row.dek_cipher, &row.dek_nonce, b"my2fauth:dek:v1"))
}

/// Rewraps an existing DEK with a new password.
pub fn rewrap_dek(password: &str, dek: &[u8]) -> Result<CryptoKeyMaterial> {
    let mut salt = vec![0_u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    let params = KdfParams::default();
    let kek = derive_key(password, &salt, &params)?;
    let (dek_cipher, dek_nonce) = aead::encrypt(&kek, dek, DEK_AAD)?;
    Ok(CryptoKeyMaterial {
        kdf_algorithm: "argon2id".to_string(),
        kdf_params_json: serde_json::to_string(&params)?,
        salt,
        dek_cipher,
        dek_nonce,
    })
}

/// Material persisted for a wrapped DEK.
#[derive(Debug, Clone)]
pub struct CryptoKeyMaterial {
    /// KDF algorithm identifier.
    pub kdf_algorithm: String,
    /// JSON encoded KDF parameters.
    pub kdf_params_json: String,
    /// KDF salt.
    pub salt: Vec<u8>,
    /// Wrapped DEK ciphertext.
    pub dek_cipher: Vec<u8>,
    /// Wrapped DEK nonce.
    pub dek_nonce: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_legacy_my2fauth_encryption_key_after_rebranding() {
        let password = "legacy-test-password";
        let salt = random_salt();
        let params = KdfParams::default();
        let kek = derive_key(password, &salt, &params).unwrap();
        let dek = aead::random_dek();
        let (dek_cipher, dek_nonce) = aead::encrypt(&kek, &dek, b"my2fauth:dek:v1").unwrap();
        let row = CryptoKeyRow {
            id: 1,
            kdf_algorithm: "argon2id".to_string(),
            kdf_params_json: serde_json::to_string(&params).unwrap(),
            salt,
            dek_cipher,
            dek_nonce,
            enabled: true,
        };
        assert_eq!(unwrap_dek(password, &row).unwrap(), dek);
        assert!(unwrap_dek("wrong-password", &row).is_err());
    }
}
