//! Import, export, and QR commands.

use std::fs;

use tauri::State;

use crate::db::repositories::accounts;
use crate::domain::account::AccountUpsert;
use crate::domain::import::{
    CommitImportRequest, DuplicateStrategy, ExportFormat, ExportRequest, ExportResult,
    ImportDetection, ImportInput, ImportOptions, ImportPreview, ImportResult,
};
use crate::error::Result;
use crate::import_export::{exporters, registry};
use crate::qr;
use crate::state::AppState;

/// Decodes text from a QR image file.
#[tauri::command]
pub fn decode_qr_image(path: String) -> Result<serde_json::Value> {
    let text = qr::decoder::decode_qr_image(&path)?;
    let detected_format = if text.starts_with("otpauth-migration://") {
        "google_migration"
    } else if text.starts_with("otpauth://") || text.starts_with("steam://") {
        "otpauth"
    } else {
        "unknown"
    };
    Ok(serde_json::json!({
        "text": text,
        "detectedFormat": detected_format
    }))
}

/// Detects the import format for a file or text payload.
#[tauri::command]
pub fn detect_import(input: ImportInput) -> Result<ImportDetection> {
    registry::detect_import(&input)
}

/// Parses a file or text payload without writing to the database.
#[tauri::command]
pub fn parse_import(input: ImportInput, password: Option<String>) -> Result<ImportPreview> {
    registry::parse_import(&input, &ImportOptions { password })
}

/// Commits selected import preview items into the database.
#[tauri::command]
pub fn commit_import(
    state: State<'_, AppState>,
    request: CommitImportRequest,
) -> Result<ImportResult> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    let mut inserted = 0;
    let mut skipped = 0;
    let mut replaced = 0;
    for item in request.items {
        let Some(account) = item.account else {
            skipped += 1;
            continue;
        };
        if let Some(existing_id) = accounts::find_duplicate(&conn, &account)? {
            match request.duplicate_strategy {
                DuplicateStrategy::Skip => {
                    skipped += 1;
                    continue;
                }
                DuplicateStrategy::Replace => {
                    let upsert = account.into_upsert();
                    accounts::update_account(
                        &mut conn,
                        existing_id,
                        &upsert,
                        dek.as_deref().map(|z| z.as_slice()),
                    )?;
                    replaced += 1;
                }
                DuplicateStrategy::KeepBoth => {
                    let upsert = account.into_upsert();
                    accounts::create_account(
                        &mut conn,
                        &upsert,
                        dek.as_deref().map(|z| z.as_slice()),
                    )?;
                    inserted += 1;
                }
            }
        } else {
            let upsert: AccountUpsert = account.into_upsert();
            accounts::create_account(&mut conn, &upsert, dek.as_deref().map(|z| z.as_slice()))?;
            inserted += 1;
        }
    }
    Ok(ImportResult {
        inserted,
        skipped,
        replaced,
    })
}

/// Exports selected accounts to a file.
#[tauri::command]
pub fn export_accounts(
    state: State<'_, AppState>,
    request: ExportRequest,
) -> Result<ExportResult> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    let mut items = Vec::new();
    for id in &request.ids {
        items.push(accounts::get_account(
            &conn,
            *id,
            true,
            dek.as_deref().map(|z| z.as_slice()),
        )?);
    }
    let payload = match request.format {
        ExportFormat::TwoFAuthJson => exporters::twofauth_json::export(&items)?,
        ExportFormat::OtpAuth => exporters::otpauth::export(&items),
    };
    fs::write(&request.destination, payload)?;
    Ok(ExportResult {
        path: request.destination,
        count: items.len(),
    })
}
