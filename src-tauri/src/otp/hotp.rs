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
        return Err(AppError::Otp("验证码位数必须在 1 到 10 之间".to_string()));
    }
    let secret_bytes = decode_secret(secret)?;
    let counter_bytes = counter.to_be_bytes();
    let digest = match algorithm {
        OtpAlgorithm::Sha1 => hmac_sha1_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Sha256 => hmac_sha256_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Sha512 => hmac_sha512_digest(&secret_bytes, &counter_bytes)?,
        OtpAlgorithm::Md5 => {
            return Err(AppError::Otp(
                "已保留 MD5 导入数据，但不支持生成 MD5 OTP".to_string(),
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
        .map_err(|error| AppError::Otp(format!("HMAC 密钥无效：{error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn hmac_sha256_digest(secret: &[u8], message: &[u8]) -> Result<Vec<u8>> {
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(secret)
        .map_err(|error| AppError::Otp(format!("HMAC 密钥无效：{error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn hmac_sha512_digest(secret: &[u8], message: &[u8]) -> Result<Vec<u8>> {
    let mut mac = <Hmac<Sha512> as Mac>::new_from_slice(secret)
        .map_err(|error| AppError::Otp(format!("HMAC 密钥无效：{error}")))?;
    mac.update(message);
    Ok(mac.finalize().into_bytes().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::account::OtpAlgorithm;

    const RFC_4226_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    macro_rules! rfc_4226_hotp_case {
        ($name:ident, $counter:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(
                    generate_hotp(RFC_4226_SECRET, $counter, 6, OtpAlgorithm::Sha1).unwrap(),
                    $expected
                );
            }
        };
    }

    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_0, 0, "755224");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_1, 1, "287082");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_2, 2, "359152");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_3, 3, "969429");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_4, 4, "338314");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_5, 5, "254676");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_6, 6, "287922");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_7, 7, "162583");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_8, 8, "399871");
    rfc_4226_hotp_case!(rfc_4226_appendix_d_count_9, 9, "520489");
}
