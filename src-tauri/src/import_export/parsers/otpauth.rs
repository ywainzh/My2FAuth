//! Parser for plain otpauth URI lists.

use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::Result;
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::uri::parse_otpauth_uri;

/// Parser for one or more otpauth URI lines.
pub struct OtpAuthParser;

impl ImportParser for OtpAuthParser {
    fn id(&self) -> &'static str {
        "otpauth"
    }

    fn label(&self) -> &'static str {
        "otpauth URI"
    }

    fn detect(&self, input: &str) -> Detection {
        let lines: Vec<_> = input
            .lines()
            .map(|line| line.trim().trim_start_matches('\u{feff}'))
            .filter(|line| !line.is_empty())
            .collect();
        if !lines.is_empty()
            && lines.iter().all(|line| {
                let lower = line.to_ascii_lowercase();
                lower.starts_with("otpauth://") || lower.starts_with("steam://")
            })
        {
            Detection {
                confidence: 80,
                needs_password: false,
            }
        } else {
            Detection::none()
        }
    }

    fn parse(&self, input: &str, _options: &ImportOptions) -> Result<ImportPreview> {
        let items = input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .enumerate()
            .map(|(index, line)| match parse_otpauth_uri(line.trim(), None) {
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
