//! HOTP implementation based on RFC 4226.

use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Sha256, Sha512};

use crate::domain::account::OtpAlgorithm;
use crate::error::{AppError, Result};
use crate::otp::base32::decode_secret;

/// Generates an HOTP code for a Base32 secret and counter.
pub fn generate_hotp(
    secret: &str,
    counter: u64,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String> {
    if !(1..=10).contains(&digits) {
        return Err(AppError::Otp("digits must be between 1 and 10".to_string()));
    }
    let secret_bytes = decode_secret(secret)?;
    let counter_bytes = counter.to_be_bytes();
    let digest = match algorithm {
        OtpAlgorithm::Sha1 => hmac_sha1_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Sha256 => hmac_sha256_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Sha512 => hmac_sha512_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Md5 => {
            return Err(AppError::Otp(
                "MD5 import is preserved but OTP generation is not supported".to_string(),
            ))
        }
    };
    let offset = (digest[digest.len() - 1] & 0x0f) as usize;
    let binary = ((u32::from(digest[offset]) & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    let modulo = 10_u32.pow(digits);
    Ok(format!("{:0width$}", binary % modulo, width = digits as usize))
}

/// Returns a raw HMAC-SHA1 digest.
pub fn hmac_sha1_digest(secret: &[u8], message: &[u8]) -> Result<Vec<u8>> {
    let mut mac = <Hmac<Sha1> as Mac>::new_from_slice(secret)
        .map_err(|error| AppError::Otp(format!("invalid HMAC key: {error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn hmac_sha256_digest(secret: &[u8], message: &[u8]) -> Result<Vec<u8>> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(secret)
        .map_err(|error| AppError::Otp(format!("invalid HMAC key: {error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn hmac_sha512_digest(secret: &[u8], message: &[u8]) -> Result<Vec<u8>> {
    let mut mac = <Hmac<Sha512> as Mac>::new_from_slice(secret)
        .map_err(|error| AppError::Otp(format!("invalid HMAC key: {error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::account::OtpAlgorithm;

    #[test]
    fn rfc_4226_vectors_match() {
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        let expected = [
            "755224", "287082", "359152", "969429", "338314", "254676", "287922", "162583",
            "399871", "520489",
        ];
        for (counter, code) in expected.iter().enumerate() {
            assert_eq!(
                generate_hotp(secret, counter as u64, 6, OtpAlgorithm::Sha1).unwrap(),
                *code
            );
        }
    }
}
