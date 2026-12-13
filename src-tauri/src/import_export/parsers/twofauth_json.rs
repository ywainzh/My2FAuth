//! Parser for the 2FAuth JSON export format.

use serde_json::Value;

use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::{AppError, Result};
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::base32::normalize_secret;

/// Parser for 2FAuth JSON exports.
pub struct TwoFAuthJsonParser;

impl ImportParser for TwoFAuthJsonParser {
    fn id(&self) -> &'static str {
        "twofauth_json"
    }

    fn label(&self) -> &'static str {
        "2FAuth JSON"
    }

    fn detect(&self, input: &str) -> Detection {
        let Ok(json) = serde_json::from_str::<Value>(input) else {
            return Detection::none();
        };
        let is_twofauth = json
            .get("app")
            .and_then(Value::as_str)
            .map(|app| {
                app.starts_with("2fauth_")
                    || app.starts_with("Vaultick")
                    || app.starts_with("My2FAuth")
            })
            .unwrap_or(false)
            && json.get("data").and_then(Value::as_array).is_some();
        if is_twofauth {
            Detection {
                confidence: 100,
                needs_password: false,
            }
        } else {
            Detection::none()
        }
    }

    fn parse(&self, input: &str, _options: &ImportOptions) -> Result<ImportPreview> {
        let json = serde_json::from_str::<Value>(input)?;
        let data = json
            .get("data")
            .and_then(Value::as_array)
            .ok_or_else(|| AppError::Import("2FAuth JSON 缺少 data 数组".to_string()))?;
        let items = data
            .iter()
            .enumerate()
            .map(|(index, value)| match parse_item(value) {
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

fn parse_item(value: &Value) -> Result<AccountDraft> {
    let otp_type = value
        .get("otp_type")
        .and_then(Value::as_str)
        .and_then(OtpType::parse)
        .ok_or_else(|| AppError::Import("不支持的 otp_type".to_string()))?;
    let service = string_field(value, "service")?;
    let account_name = string_field(value, "account")?;
    let secret = string_field(value, "secret")?;
    let algorithm = OtpAlgorithm::parse_or_default(value.get("algorithm").and_then(Value::as_str));
    let digits = value.get("digits").and_then(Value::as_u64).unwrap_or(6) as u32;
    let period = value.get("period").and_then(Value::as_u64).map(|v| v as u32);
    let counter = value.get("counter").and_then(Value::as_u64);
    Ok(AccountDraft {
        service,
        account_name,
        otp_type,
        secret: normalize_secret(&secret),
        algorithm,
        digits,
        period,
        counter,
        uri: value.get("legacy_uri").and_then(Value::as_str).map(ToString::to_string),
        icon_mime: value.get("icon_mime").and_then(Value::as_str).map(ToString::to_string),
        icon_data: value.get("icon_file").and_then(Value::as_str).map(ToString::to_string),
    })
}

fn string_field(value: &Value, key: &str) -> Result<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| AppError::Import(format!("{key} 不能为空")))
}
