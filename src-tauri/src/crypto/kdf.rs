//! Password hashing and Argon2id key derivation.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, Result};

/// Argon2id parameters persisted with encrypted data.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KdfParams {
    /// Memory cost in KiB.
    pub memory_kib: u32,
    /// Iteration count.
    pub iterations: u32,
    /// Parallelism lanes.
    pub parallelism: u32,
}

impl Default for KdfParams {
    fn default() -> Self {
        Self {
            memory_kib: 19_456,
            iterations: 2,
            parallelism: 1,
        }
    }
}

/// Hashes a profile password using Argon2id PHC format.
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = argon2_instance(&KdfParams::default())?;
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| AppError::Crypto(format!("password hashing failed: {error}")))
}

/// Verifies a password against an Argon2 PHC hash.
pub fn verify_password(password: &str, password_hash: &str) -> Result<bool> {
    let parsed = PasswordHash::new(password_hash)
        .map_err(|error| AppError::Crypto(format!("invalid password hash: {error}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

/// Derives a 32-byte key from a password, salt, and persisted parameters.
pub fn derive_key(password: &str, salt: &[u8], params: &KdfParams) -> Result<Vec<u8>> {
    let argon2 = argon2_instance(params)?;
    let mut output = vec![0_u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut output)
        .map_err(|error| AppError::Crypto(format!("key derivation failed: {error}")))?;
    Ok(output)
}

/// Generates a random salt for key derivation.
pub fn random_salt() -> Vec<u8> {
    use rand::RngCore;
    let mut salt = vec![0_u8; 16];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}

fn argon2_instance(params: &KdfParams) -> Result<Argon2<'static>> {
    let params = Params::new(
        params.memory_kib,
        params.iterations,
        params.parallelism,
        Some(32),
    )
    .map_err(|error| AppError::Crypto(format!("invalid Argon2 parameters: {error}")))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}
