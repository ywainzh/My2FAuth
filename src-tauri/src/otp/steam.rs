//! Steam Guard flavored TOTP generation.

use crate::error::Result;
use crate::otp::base32::decode_secret;
use crate::otp::hotp::hmac_sha1_digest;

const STEAM_CHARS: &[u8] = b"23456789BCDFGHJKMNPQRTVWXY";

/// Generates a five-character Steam Guard code.
pub fn generate_steam_code(secret: &str, timestamp: i64) -> Result<String> {
    let secret_bytes = decode_secret(secret)?;
    let counter = (timestamp.max(0) as u64) / 30;
    let counter_bytes = counter.to_be_bytes();
    let digest = hmac_sha1_digest(&secret_bytes, &counter_bytes)?;
    let offset = (digest[digest.len() - 1] & 0x0f) as usize;
    let mut full_code = ((u32::from(digest[offset]) & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    let mut output = String::with_capacity(5);
    for _ in 0..5 {
        output.push(STEAM_CHARS[(full_code % STEAM_CHARS.len() as u32) as usize] as char);
        full_code /= STEAM_CHARS.len() as u32;
    }
    Ok(output)
}
