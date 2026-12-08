//! Import parser registry and dispatch logic.

use crate::domain::import::{ImportDetection, ImportInput, ImportOptions, ImportPreview};
use crate::error::{AppError, Result};
use crate::import_export::parsers::{
    aegis::AegisParser, authy::AuthyParser, freeotp::FreeOtpParser,
    google_migration::GoogleMigrationParser, otpauth::OtpAuthParser,
    twofauth_json::TwoFAuthJsonParser,
};
use crate::import_export::types::{read_input, ImportParser};

/// Detects the best parser for an import input.
pub fn detect_import(input: &ImportInput) -> Result<ImportDetection> {
    let text = read_input(input)?;
    let parser = parser_for(&text)?;
    let detection = parser.detect(&text);
    Ok(ImportDetection {
        format: parser.id().to_string(),
        label: parser.label().to_string(),
        confidence: detection.confidence,
        needs_password: detection.needs_password,
    })
}

/// Parses an import input with the highest-confidence parser.
pub fn parse_import(input: &ImportInput, options: &ImportOptions) -> Result<ImportPreview> {
    let text = read_input(input)?;
    let parser = parser_for(&text)?;
    parser.parse(&text, options)
}

fn parsers() -> Vec<Box<dyn ImportParser>> {
    vec![
        Box::new(TwoFAuthJsonParser),
        Box::new(GoogleMigrationParser),
        Box::new(AegisParser),
        Box::new(AuthyParser),
        Box::new(FreeOtpParser),
        Box::new(OtpAuthParser),
    ]
}

fn parser_for(text: &str) -> Result<Box<dyn ImportParser>> {
    parsers()
        .into_iter()
        .map(|parser| {
            let detection = parser.detect(text);
            (parser, detection.confidence)
        })
        .filter(|(_, confidence)| *confidence > 0)
        .max_by_key(|(_, confidence)| *confidence)
        .map(|(parser, _)| parser)
        .ok_or_else(|| {
            AppError::Import(
                "不支持的导入格式（仅支持 2FA 密钥二维码、otpauth 链接或 2FAuth/Aegis/Authy/FreeOTP 导出文件）"
                    .to_string(),
            )
        })
}
