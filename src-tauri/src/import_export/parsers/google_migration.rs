//! Parser for Google Authenticator migration protobuf URIs.

use base64::Engine;
use prost::Message;

use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::{AppError, Result};
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::base32::encode_secret;

pub mod google_auth {
    //! Generated Google Authenticator protobuf types.
    #![allow(missing_docs)]
    include!(concat!(env!("OUT_DIR"), "/google_auth.rs"));
}

/// Parser for Google Authenticator migration QR payloads.
pub struct GoogleMigrationParser;

impl ImportParser for GoogleMigrationParser {
    fn id(&self) -> &'static str {
        "google_migration"
    }

    fn label(&self) -> &'static str {
        "Google Authenticator"
    }

    fn detect(&self, input: &str) -> Detection {
        let lines: Vec<_> = input
            .lines()
            .map(|line| line.trim().trim_start_matches('\u{feff}'))
            .filter(|line| !line.is_empty())
            .collect();
        if !lines.is_empty()
            && lines
                .iter()
                .all(|line| line.to_ascii_lowercase().starts_with("otpauth-migration://"))
        {
            Detection {
                confidence: 100,
                needs_password: false,
            }
        } else {
            Detection::none()
        }
    }

    fn parse(&self, input: &str, _options: &ImportOptions) -> Result<ImportPreview> {
        let mut items = Vec::new();
        for line in input.lines().filter(|line| !line.trim().is_empty()) {
            let payload = decode_payload(line.trim())?;
            for parameter in payload.otp_parameters {
                let index = items.len();
                items.push(match parse_parameter(parameter) {
                    Ok(account) => ImportPreviewItem {
                        index,
                        account: Some(account),
                        status: ImportItemStatus::Ready,
                        message: None,
                    },
                    Err(error) => ImportPreviewItem {
                        index,
                        account: None,
                        status: ImportItemStatus::Invalid,
                        message: Some(error.to_string()),
                    },
                });
            }
        }
        Ok(ImportPreview {
            format: self.id().to_string(),
            label: self.label().to_string(),
            items,
        })
    }
}

fn decode_payload(uri: &str) -> Result<google_auth::Payload> {
    let trimmed = uri.trim().trim_start_matches('\u{feff}');
    let parsed = url::Url::parse(trimmed)
        .map_err(|_| AppError::Import("Google Authenticator 迁移 URI 无效".to_string()))?;
    if !parsed.scheme().eq_ignore_ascii_case("otpauth-migration") {
        return Err(AppError::Import("Google Authenticator 迁移 URI 无效".to_string()));
    }
    let data = parsed
        .query_pairs()
        .find(|(key, _)| key.eq_ignore_ascii_case("data"))
        .map(|(_, value)| value.into_owned())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| AppError::Import("Google Authenticator 迁移 URI 缺少 data 参数".to_string()))?;

    let normalized = data.trim().replace(' ', "+");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(normalized.as_bytes())
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(normalized.as_bytes()))
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(normalized.as_bytes()))
        .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(normalized.as_bytes()))?;
    Ok(google_auth::Payload::decode(bytes.as_slice())?)
}

fn parse_parameter(parameter: google_auth::payload::OtpParameters) -> Result<AccountDraft> {
    let otp_type = match parameter.r#type {
        1 => OtpType::Hotp,
        2 => OtpType::Totp,
        _ => return Err(AppError::Import("不支持的 Google OTP 类型".to_string())),
    };
    let algorithm = match parameter.algorithm {
        2 => OtpAlgorithm::Sha256,
        3 => OtpAlgorithm::Sha512,
        4 => OtpAlgorithm::Md5,
        _ => OtpAlgorithm::Sha1,
    };
    let digits = match parameter.digits {
        2 => 8,
        _ => 6,
    };
    let (service, name) = resolve_service_and_account(parameter.name, parameter.issuer);
    Ok(AccountDraft {
        service,
        account_name: if name.is_empty() { "账户".to_string() } else { name },
        otp_type,
        secret: encode_secret(&parameter.secret),
        algorithm,
        digits,
        period: if otp_type == OtpType::Totp {
            Some(if parameter.period > 0 { parameter.period as u32 } else { 30 })
        } else {
            None
        },
        counter: if otp_type == OtpType::Hotp {
            Some(parameter.counter.max(0) as u64)
        } else {
            None
        },
        uri: None,
        icon_mime: None,
        icon_data: None,
    })
}

fn resolve_service_and_account(name: String, issuer: String) -> (String, String) {
    let issuer = issuer.trim();
    let mut account_name = name.trim().to_string();

    if !issuer.is_empty() {
        let prefix = format!("{issuer}:");
        if account_name.starts_with(&prefix) {
            account_name = account_name[prefix.len()..].trim().to_string();
        }
        return (canonical_service_name(issuer), account_name);
    }

    if let Some((separator_index, separator)) = account_name
        .char_indices()
        .find(|(_, character)| matches!(character, ':' | '：'))
    {
        let service = account_name[..separator_index].trim();
        let account = account_name[separator_index + separator.len_utf8()..].trim();
        if !service.is_empty() && !account.is_empty() {
            return (canonical_service_name(service), account.to_string());
        }
    }

    let service = account_name
        .rsplit_once('@')
        .map(|(_, domain)| domain.trim())
        .filter(|domain| {
            domain.eq_ignore_ascii_case("gmail.com")
                || domain.eq_ignore_ascii_case("googlemail.com")
        })
        .map(|_| "Google".to_string())
        .unwrap_or_else(|| "未命名服务".to_string());

    (service, account_name)
}

fn canonical_service_name(service: &str) -> String {
    if service.eq_ignore_ascii_case("github") {
        "GitHub".to_string()
    } else if service.eq_ignore_ascii_case("google")
        || service.eq_ignore_ascii_case("gmail")
    {
        "Google".to_string()
    } else {
        service.trim().to_string()
    }
}
