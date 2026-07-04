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
        return Err(AppError::Otp("周期必须大于 0".to_string()));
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

    const RFC_6238_SHA1_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    const RFC_6238_SHA256_SECRET: &str =
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZA====";
    const RFC_6238_SHA512_SECRET: &str =
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQGEZDGNA=";

    macro_rules! rfc_6238_totp_case {
        ($name:ident, $secret:expr, $algorithm:expr, $timestamp:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(
                    generate_totp($secret, $timestamp, 30, 8, $algorithm).unwrap(),
                    $expected
                );
            }
        };
    }

    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_59, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 59, "94287082");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_1111111109, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 1111111109, "07081804");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_1111111111, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 1111111111, "14050471");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_1234567890, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 1234567890, "89005924");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_2000000000, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 2000000000, "69279037");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha1_time_20000000000, RFC_6238_SHA1_SECRET, OtpAlgorithm::Sha1, 20000000000, "65353130");

    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_59, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 59, "46119246");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_1111111109, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 1111111109, "68084774");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_1111111111, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 1111111111, "67062674");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_1234567890, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 1234567890, "91819424");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_2000000000, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 2000000000, "90698825");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha256_time_20000000000, RFC_6238_SHA256_SECRET, OtpAlgorithm::Sha256, 20000000000, "77737706");

    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_59, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 59, "90693936");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_1111111109, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 1111111109, "25091201");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_1111111111, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 1111111111, "99943326");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_1234567890, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 1234567890, "93441116");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_2000000000, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 2000000000, "38618901");
    rfc_6238_totp_case!(rfc_6238_appendix_b_sha512_time_20000000000, RFC_6238_SHA512_SECRET, OtpAlgorithm::Sha512, 20000000000, "47863826");
}
