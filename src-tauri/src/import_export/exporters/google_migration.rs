//! Google Authenticator migration payload exporter.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use prost::Message;

use crate::domain::account::{AccountDetail, OtpAlgorithm, OtpType};
use crate::error::{AppError, Result};
use crate::import_export::parsers::google_migration::google_auth;
use crate::otp::base32::decode_secret;

/// Exports one compatible account as a Google Authenticator migration URI.
pub fn export(account: &AccountDetail) -> Result<String> {
    let otp_type = match account.otp_type {
        OtpType::Totp => {
            if account.period.unwrap_or(30) != 30 {
                return Err(AppError::Export(
                    "Google Authenticator 专用迁移仅支持 30 秒 TOTP 周期".to_string(),
                ));
            }
            google_auth::payload::OtpType::Totp
        }
        OtpType::Hotp => google_auth::payload::OtpType::Hotp,
        OtpType::Steam => {
            return Err(AppError::Export(
                "Google Authenticator 不支持 Steam Guard 账户".to_string(),
            ));
        }
    };

    let digits = match account.digits {
        6 => google_auth::payload::DigitCount::Six,
        8 => google_auth::payload::DigitCount::Eight,
        value => {
            return Err(AppError::Export(format!(
                "Google Authenticator 专用迁移不支持 {value} 位验证码"
            )));
        }
    };

    let secret = account
        .secret
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| AppError::Export("账户缺少可导出的密钥".to_string()))?;
    let counter = i64::try_from(account.counter.unwrap_or(0))
        .map_err(|_| AppError::Export("HOTP 计数器超出 Google Authenticator 支持范围".to_string()))?;
    let batch_id = (account.id.rem_euclid(i64::from(i32::MAX) - 1) + 1) as i32;

    let payload = google_auth::Payload {
        otp_parameters: vec![google_auth::payload::OtpParameters {
            secret: decode_secret(secret)?,
            name: account.account_name.clone(),
            issuer: account.service.clone(),
            algorithm: google_algorithm(account.algorithm) as i32,
            digits: digits as i32,
            r#type: otp_type as i32,
            counter,
            period: if account.otp_type == OtpType::Totp {
                30
            } else {
                0
            },
        }],
        version: 1,
        batch_size: 1,
        batch_index: 0,
        batch_id,
    };
    let encoded = STANDARD.encode(payload.encode_to_vec());
    Ok(format!(
        "otpauth-migration://offline?data={}",
        urlencoding::encode(&encoded)
    ))
}

fn google_algorithm(value: OtpAlgorithm) -> google_auth::payload::Algorithm {
    match value {
        OtpAlgorithm::Sha1 => google_auth::payload::Algorithm::Sha1,
        OtpAlgorithm::Sha256 => google_auth::payload::Algorithm::Sha256,
        OtpAlgorithm::Sha512 => google_auth::payload::Algorithm::Sha512,
        OtpAlgorithm::Md5 => google_auth::payload::Algorithm::Md5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::import::{ImportInput, ImportOptions};
    use crate::import_export::registry;

    const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";

    #[test]
    fn totp_round_trip_preserves_google_migration_fields() {
        let account = test_account(OtpType::Totp);

        let parsed = parse_export(&account);

        assert_eq!(parsed.service, account.service);
        assert_eq!(parsed.account_name, account.account_name);
        assert_eq!(parsed.otp_type, OtpType::Totp);
        assert_eq!(parsed.algorithm, OtpAlgorithm::Sha1);
        assert_eq!(parsed.digits, 6);
        assert_eq!(parsed.period, Some(30));
        assert_eq!(parsed.secret, TEST_SECRET);
    }

    #[test]
    fn hotp_round_trip_preserves_counter() {
        let mut account = test_account(OtpType::Hotp);
        account.period = None;
        account.counter = Some(42);

        let parsed = parse_export(&account);

        assert_eq!(parsed.otp_type, OtpType::Hotp);
        assert_eq!(parsed.counter, Some(42));
    }

    #[test]
    fn steam_account_is_rejected() {
        let account = test_account(OtpType::Steam);

        assert!(export(&account).is_err());
    }

    #[test]
    fn non_standard_totp_period_is_rejected() {
        let mut account = test_account(OtpType::Totp);
        account.period = Some(60);

        assert!(export(&account).is_err());
    }

    #[test]
    fn unsupported_digit_count_is_rejected() {
        let mut account = test_account(OtpType::Totp);
        account.digits = 7;

        assert!(export(&account).is_err());
    }

    fn parse_export(account: &AccountDetail) -> crate::domain::account::AccountDraft {
        let uri = export(account).unwrap();
        let preview = registry::parse_import(
            &ImportInput {
                path: None,
                payload: Some(uri),
            },
            &ImportOptions::default(),
        )
        .unwrap();
        preview.items[0].account.clone().unwrap()
    }

    fn test_account(otp_type: OtpType) -> AccountDetail {
        AccountDetail {
            id: 7,
            service: "My2FAuth-Test".to_string(),
            account_name: "test@example.com".to_string(),
            otp_type,
            algorithm: OtpAlgorithm::Sha1,
            digits: 6,
            period: Some(30),
            counter: None,
            secret: Some(TEST_SECRET.to_string()),
            uri: None,
            group_ids: Vec::new(),
            icon_id: None,
            order_index: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }
}
