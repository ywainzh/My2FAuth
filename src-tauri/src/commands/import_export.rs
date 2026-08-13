//! Import, export, and QR commands.

use std::fs;

use rusqlite::Connection;
use tauri::State;

use crate::db::repositories::accounts;
use crate::domain::account::AccountUpsert;
use crate::domain::import::{
    CommitImportRequest, DuplicateStrategy, ExportFormat, ExportRequest, ExportResult,
    ImportDetection, ImportInput, ImportItemStatus, ImportOptions, ImportPreview, ImportResult,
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
pub fn parse_import(
    state: State<'_, AppState>,
    input: ImportInput,
    password: Option<String>,
) -> Result<ImportPreview> {
    let mut preview = registry::parse_import(&input, &ImportOptions { password })?;
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    mark_duplicate_items(
        &conn,
        dek.as_deref().map(|key| key.as_slice()),
        &mut preview,
    )?;
    Ok(preview)
}

fn mark_duplicate_items(
    conn: &Connection,
    dek: Option<&[u8]>,
    preview: &mut ImportPreview,
) -> Result<()> {
    for item in &mut preview.items {
        let Some(account) = item.account.as_ref() else {
            continue;
        };
        if accounts::find_duplicate(conn, account, dek)?.is_some() {
            item.status = ImportItemStatus::Duplicate;
            item.message = Some("账户已存在，完成时将跳过".to_string());
        }
    }
    Ok(())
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
        if let Some(existing_id) = accounts::find_duplicate(
            &conn,
            &account,
            dek.as_deref().map(|key| key.as_slice()),
        )? {
            match request.duplicate_strategy {
                DuplicateStrategy::Skip => {
                    accounts::enrich_placeholder_metadata(
                        &conn,
                        existing_id,
                        &account.service,
                        &account.account_name,
                    )?;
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

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::*;
    use crate::db::migrations::run_migrations;
    use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
    use crate::domain::import::{ImportPreviewItem, ImportItemStatus};

    const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";

    #[test]
    fn preview_marks_same_otp_identity_as_duplicate() {
        let mut conn = test_connection();
        let stored = test_draft("Stored Service", "stored@example.com", TEST_SECRET);
        accounts::create_account(&mut conn, &stored.clone().into_upsert(), None).unwrap();
        let mut preview = preview_with(test_draft(
            "Renamed Service",
            "renamed@example.com",
            TEST_SECRET,
        ));

        mark_duplicate_items(&conn, None, &mut preview).unwrap();

        assert!(matches!(preview.items[0].status, ImportItemStatus::Duplicate));
        assert_eq!(
            preview.items[0].message.as_deref(),
            Some("账户已存在，完成时将跳过")
        );
    }

    fn test_connection() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        run_migrations(&conn).unwrap();
        conn
    }

    fn test_draft(service: &str, account_name: &str, secret: &str) -> AccountDraft {
        AccountDraft {
            service: service.to_string(),
            account_name: account_name.to_string(),
            otp_type: OtpType::Totp,
            secret: secret.to_string(),
            algorithm: OtpAlgorithm::Sha1,
            digits: 6,
            period: Some(30),
            counter: None,
            uri: None,
            icon_mime: None,
            icon_data: None,
        }
    }

    fn preview_with(account: AccountDraft) -> ImportPreview {
        ImportPreview {
            format: "otpauth".to_string(),
            label: "OTP Auth URI".to_string(),
            items: vec![ImportPreviewItem {
                index: 0,
                account: Some(account),
                status: ImportItemStatus::Ready,
                message: None,
            }],
        }
    }
}
