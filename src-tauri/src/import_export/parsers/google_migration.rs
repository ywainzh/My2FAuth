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
        let lines: Vec<_> = input.lines().filter(|line| !line.trim().is_empty()).collect();
        if !lines.is_empty()
            && lines
                .iter()
                .all(|line| line.trim().starts_with("otpauth-migration://offline?data="))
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
    let data = uri
        .strip_prefix("otpauth-migration://offline?data=")
        .ok_or_else(|| AppError::Import("invalid Google migration URI".to_string()))?;
    let decoded = urlencoding::decode(data)
        .map_err(|error| AppError::Import(format!("invalid URL encoding: {error}")))?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(decoded.as_bytes())?;
    Ok(google_auth::Payload::decode(bytes.as_slice())?)
}

fn parse_parameter(parameter: google_auth::payload::OtpParameters) -> Result<AccountDraft> {
    let otp_type = match parameter.r#type {
        1 => OtpType::Hotp,
        2 => OtpType::Totp,
        _ => return Err(AppError::Import("unsupported Google OTP type".to_string())),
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
    let mut name = parameter.name;
    let service = parameter.issuer;
    if !service.is_empty() {
        let prefix = format!("{service}:");
        if name.starts_with(&prefix) {
            name = name[prefix.len()..].to_string();
        }
    }
    Ok(AccountDraft {
        service: if service.is_empty() { "Imported".to_string() } else { service },
        account_name: if name.is_empty() { "Account".to_string() } else { name },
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
