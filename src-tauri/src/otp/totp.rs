//! TOTP implementation based on RFC 6238.

use crate::domain::account::OtpAlgorithm;
use crate::error::{AppError, Result};
use crate::otp::hotp::generate_hotp;

/// Generates a TOTP code for a timestamp and period.
pub fn generate_totp(
    secret: &str,
    timestamp: i64,
    period: u32,
    digits: u32,
    algorithm: OtpAlgorithm,
) -> Result<String> {
    if period == 0 {
        return Err(AppError::Otp("period must be greater than zero".to_string()));
    }
    let counter = (timestamp.max(0) as u64) / u64::from(period);
    generate_hotp(secret, counter, digits, algorithm)
}

/// Returns seconds until the current TOTP window expires.
pub fn totp_expires_in(timestamp: i64, period: u32) -> u32 {
    if period == 0 {
        return 0;
    }
    let elapsed = timestamp.max(0) as u32 % period;
    period - elapsed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::account::OtpAlgorithm;

    #[test]
    fn rfc_6238_sha1_vectors_match() {
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        let cases = [
            (59, "94287082"),
            (1111111109, "07081804"),
            (1111111111, "14050471"),
            (1234567890, "89005924"),
            (2000000000, "69279037"),
            (20000000000, "65353130"),
        ];
        for (timestamp, code) in cases {
            assert_eq!(
                generate_totp(secret, timestamp, 30, 8, OtpAlgorithm::Sha1).unwrap(),
                code
            );
        }
    }
}
