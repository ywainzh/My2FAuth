//! AES-256-GCM authenticated encryption helpers.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rand::RngCore;

use crate::error::{AppError, Result};

/// Generates a random 32-byte data encryption key.
pub fn random_dek() -> Vec<u8> {
    let mut key = vec![0_u8; 32];
    rand::thread_rng().fill_bytes(&mut key);
    key
}

/// Generates a random 96-bit GCM nonce.
pub fn random_nonce() -> Vec<u8> {
    let mut nonce = vec![0_u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    nonce
}

/// Encrypts bytes with AES-256-GCM and associated data.
pub fn encrypt(key: &[u8], plaintext: &[u8], aad: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    if key.len() != 32 {
        return Err(AppError::Crypto("AES-256-GCM key must be 32 bytes".to_string()));
    }
    let nonce = random_nonce();
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|error| AppError::Crypto(format!("invalid AES key: {error}")))?;
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            aes_gcm::aead::Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| AppError::Crypto("encryption failed".to_string()))?;
    Ok((ciphertext, nonce))
}

/// Decrypts AES-256-GCM bytes with associated data.
pub fn decrypt(key: &[u8], ciphertext: &[u8], nonce: &[u8], aad: &[u8]) -> Result<Vec<u8>> {
    if key.len() != 32 {
        return Err(AppError::Crypto("AES-256-GCM key must be 32 bytes".to_string()));
    }
    if nonce.len() != 12 {
        return Err(AppError::Crypto("AES-GCM nonce must be 12 bytes".to_string()));
    }
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|error| AppError::Crypto(format!("invalid AES key: {error}")))?;
    cipher
        .decrypt(
            Nonce::from_slice(nonce),
            aes_gcm::aead::Payload {
                msg: ciphertext,
                aad,
            },
        )
        .map_err(|_| AppError::Crypto("decryption failed".to_string()))
}
