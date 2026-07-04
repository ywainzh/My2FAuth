//! Parser for local Authy-compatible exporter files.

use serde_json::Value;

use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::{AppError, Result};
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::base32::normalize_secret;
use crate::otp::uri::parse_otpauth_uri;

/// Parser for locally exported Authy JSON or URI lists.
pub struct AuthyParser;

impl ImportParser for AuthyParser {
    fn id(&self) -> &'static str {
        "authy"
    }

    fn label(&self) -> &'static str {
        "Authy export"
    }

    fn detect(&self, input: &str) -> Detection {
        let Ok(json) = serde_json::from_str::<Value>(input) else {
            return Detection::none();
        };
        let has_authy_shape = json.get("authenticator_tokens").is_some()
            || json.get("tokens").is_some()
            || json.get("items").and_then(Value::as_array).map(|items| {
                items.iter().any(|item| item.pointer("/login/totp").is_some())
            }).unwrap_or(false);
        if has_authy_shape {
            Detection {
                confidence: 70,
                needs_password: false,
            }
        } else {
            Detection::none()
        }
    }

    fn parse(&self, input: &str, _options: &ImportOptions) -> Result<ImportPreview> {
        let json = serde_json::from_str::<Value>(input)?;
        let mut drafts = Vec::new();
        collect_authy_drafts(&json, &mut drafts)?;
        let items = drafts
            .into_iter()
            .enumerate()
            .map(|(index, result)| match result {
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
            })
            .collect();
        Ok(ImportPreview {
            format: self.id().to_string(),
            label: self.label().to_string(),
            items,
        })
    }
}

fn collect_authy_drafts(value: &Value, drafts: &mut Vec<Result<AccountDraft>>) -> Result<()> {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        for item in items {
            if let Some(uri) = item.pointer("/login/totp").and_then(Value::as_str) {
                drafts.push(if uri.starts_with("steam://") || uri.starts_with("otpauth://") {
                    parse_otpauth_uri(uri, None)
                } else {
                    Err(AppError::Import("unsupported Authy item TOTP value".to_string()))
                });
            }
        }
    }
    for key in ["authenticator_tokens", "tokens"] {
        if let Some(tokens) = value.get(key).and_then(Value::as_array) {
            for token in tokens {
                drafts.push(parse_token(token));
            }
        }
    }
    Ok(())
}

fn parse_token(token: &Value) -> Result<AccountDraft> {
    if let Some(uri) = token.get("uri").and_then(Value::as_str) {
        return parse_otpauth_uri(uri, None);
    }
    let secret = token
        .get("secret")
        .or_else(|| token.get("decryptedSeed"))
        .or_else(|| token.get("seed"))
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Import("Authy token secret missing".to_string()))?;
    let issuer = token
        .get("issuer")
        .or_else(|| token.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("Authy");
    let account = token
        .get("account")
        .or_else(|| token.get("email"))
        .and_then(Value::as_str)
        .unwrap_or(issuer);
    Ok(AccountDraft {
        service: issuer.to_string(),
        account_name: account.to_string(),
        otp_type: OtpType::Totp,
        secret: normalize_secret(secret),
        algorithm: OtpAlgorithm::Sha1,
        digits: token.get("digits").and_then(Value::as_u64).unwrap_or(6) as u32,
        period: Some(token.get("period").and_then(Value::as_u64).unwrap_or(30) as u32),
        counter: None,
        uri: None,
        icon_mime: None,
        icon_data: None,
    })
}
