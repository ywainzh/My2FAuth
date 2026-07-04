//! Import and export DTOs.

use serde::{Deserialize, Serialize};

use crate::domain::account::AccountDraft;

/// Import payload supplied to parser commands.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportInput {
    /// Optional absolute file path to read.
    pub path: Option<String>,
    /// Optional text payload to parse directly.
    pub payload: Option<String>,
}

/// Options used by import parsers.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    /// Optional password for encrypted vault formats.
    pub password: Option<String>,
}

/// Parser detection score.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportDetection {
    /// Detected parser id.
    pub format: String,
    /// Human-readable format name.
    pub label: String,
    /// Confidence from 0 to 100.
    pub confidence: u8,
    /// Whether a password is required before parsing.
    pub needs_password: bool,
}

/// Import preview item status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportItemStatus {
    /// Item is ready to import.
    Ready,
    /// Item duplicates an existing account.
    Duplicate,
    /// Item is invalid and cannot be imported.
    Invalid,
    /// Item is unsupported by the current parser.
    Unsupported,
}

/// Single import preview item.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewItem {
    /// Stable item index inside the batch.
    pub index: usize,
    /// Parsed account draft when available.
    pub account: Option<AccountDraft>,
    /// Item status.
    pub status: ImportItemStatus,
    /// Optional status message.
    pub message: Option<String>,
}

/// Parsed import batch.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    /// Source format id.
    pub format: String,
    /// Human-readable format label.
    pub label: String,
    /// Items produced by the parser.
    pub items: Vec<ImportPreviewItem>,
}

/// Duplicate strategy used when committing an import.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateStrategy {
    /// Skip duplicate records.
    Skip,
    /// Replace existing duplicate records.
    Replace,
    /// Keep duplicates as separate accounts.
    KeepBoth,
}

/// Import commit request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitImportRequest {
    /// Items selected for import.
    pub items: Vec<ImportPreviewItem>,
    /// Duplicate handling strategy.
    pub duplicate_strategy: DuplicateStrategy,
}

/// Import commit result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    /// Number of inserted accounts.
    pub inserted: usize,
    /// Number of skipped accounts.
    pub skipped: usize,
    /// Number of replaced accounts.
    pub replaced: usize,
}

/// Export format.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    /// 2FAuth JSON export format.
    TwoFAuthJson,
    /// Plain otpauth URI list.
    OtpAuth,
}

/// Export command request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    /// Account ids to export.
    pub ids: Vec<i64>,
    /// Export format.
    pub format: ExportFormat,
    /// Absolute destination file path.
    pub destination: String,
    /// Whether exported 2FAuth JSON should include icons.
    pub include_icons: bool,
}

/// Export command result.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    /// Written file path.
    pub path: String,
    /// Number of exported accounts.
    pub count: usize,
}
