//! Parser for FreeOTP exports and generic JSON containing otpauth URIs.

use serde_json::Value;

use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::Result;
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::uri::parse_otpauth_uri;

/// Parser for FreeOTP and generic otpauth JSON files.
pub struct FreeOtpParser;

impl ImportParser for FreeOtpParser {
    fn id(&self) -> &'static str {
        "freeotp"
    }

    fn label(&self) -> &'static str {
        "FreeOTP JSON"
    }

    fn detect(&self, input: &str) -> Detection {
        let Ok(json) = serde_json::from_str::<Value>(input) else {
            return Detection::none();
        };
        if collect_uris(&json).is_empty() {
            Detection::none()
        } else {
            Detection {
                confidence: 65,
                needs_password: false,
            }
        }
    }

    fn parse(&self, input: &str, _options: &ImportOptions) -> Result<ImportPreview> {
        let json = serde_json::from_str::<Value>(input)?;
        let items = collect_uris(&json)
            .into_iter()
            .enumerate()
            .map(|(index, uri)| match parse_otpauth_uri(&uri, None) {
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

fn collect_uris(value: &Value) -> Vec<String> {
    let mut out = Vec::new();
    collect_uris_inner(value, &mut out);
    out
}

fn collect_uris_inner(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(text) if text.starts_with("otpauth://") || text.starts_with("steam://") => {
            out.push(text.clone())
        }
        Value::Array(items) => items.iter().for_each(|item| collect_uris_inner(item, out)),
        Value::Object(map) => map.values().for_each(|item| collect_uris_inner(item, out)),
        _ => {}
    }
}
