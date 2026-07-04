//! Import parser trait and helpers.

use std::fs;

use crate::domain::import::{ImportInput, ImportOptions, ImportPreview};
use crate::error::{AppError, Result};

/// Detection result produced by parser implementations.
#[derive(Debug, Clone)]
pub struct Detection {
    /// Confidence from 0 to 100.
    pub confidence: u8,
    /// Whether a password is required.
    pub needs_password: bool,
}

impl Detection {
    /// Creates a zero-confidence detection.
    pub fn none() -> Self {
        Self {
            confidence: 0,
            needs_password: false,
        }
    }
}

/// Import parser interface implemented by all format adapters.
pub trait ImportParser {
    /// Stable parser id.
    fn id(&self) -> &'static str;
    /// Human-readable parser label.
    fn label(&self) -> &'static str;
    /// Detects whether this parser supports the given input.
    fn detect(&self, input: &str) -> Detection;
    /// Parses input into an import preview.
    fn parse(&self, input: &str, options: &ImportOptions) -> Result<ImportPreview>;
}

/// Reads import text from either direct payload or a file path.
pub fn read_input(input: &ImportInput) -> Result<String> {
    if let Some(payload) = &input.payload {
        return Ok(payload.clone());
    }
    if let Some(path) = &input.path {
        return fs::read_to_string(path).map_err(Into::into);
    }
    Err(AppError::Import("payload or path is required".to_string()))
}
