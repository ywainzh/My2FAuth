//! Account CRUD and secret reveal commands.

use tauri::State;

use crate::db::repositories::accounts;
use crate::domain::account::{
    AccountDetail, AccountDraft, AccountQrFormat, AccountQrResult, AccountSummary, AccountUpsert,
    OtpType, RevealedSecret,
};
use crate::error::{AppError, Result};
use crate::import_export::exporters;
use crate::otp::uri::parse_otpauth_uri;
use crate::qr;
use crate::state::AppState;

/// Lists accounts, optionally filtered by group and search text.
#[tauri::command]
pub fn list_accounts(
    state: State<'_, AppState>,
    group_id: Option<i64>,
    search: Option<String>,
    include_otp: Option<bool>,
) -> Result<Vec<AccountSummary>> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let mut rows = accounts::list_accounts(&conn, group_id, search.as_deref())?;
    if include_otp.unwrap_or(false) {
        let dek = state.dek();
        for item in &mut rows {
            if let Ok(code) = crate::commands::otp::generate_for_account(&conn, item.id, dek.as_deref().map(|z| z.as_slice())) {
                item.otp = Some(code);
            }
        }
    }
    Ok(rows)
}

/// Gets one account.
#[tauri::command]
pub fn get_account(
    state: State<'_, AppState>,
    id: i64,
    include_secret: Option<bool>,
) -> Result<AccountDetail> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    accounts::get_account(&conn, id, include_secret.unwrap_or(false), dek.as_deref().map(|z| z.as_slice()))
}

/// Parses an otpauth URI without writing to the database.
#[tauri::command]
pub fn preview_account_uri(
    uri: String,
    otp_type_override: Option<OtpType>,
) -> Result<AccountDraft> {
    parse_otpauth_uri(&uri, otp_type_override)
}

/// Creates a new account.
#[tauri::command]
pub fn create_account(
    state: State<'_, AppState>,
    data: AccountUpsert,
) -> Result<AccountDetail> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    accounts::create_account(&mut conn, &data, dek.as_deref().map(|z| z.as_slice()))
}

/// Updates an existing account.
#[tauri::command]
pub fn update_account(
    state: State<'_, AppState>,
    id: i64,
    data: AccountUpsert,
) -> Result<AccountDetail> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    accounts::update_account(&mut conn, id, &data, dek.as_deref().map(|z| z.as_slice()))
}

/// Deletes accounts by id.
#[tauri::command]
pub fn delete_accounts(state: State<'_, AppState>, ids: Vec<i64>) -> Result<()> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    accounts::delete_accounts(&mut conn, &ids)
}

/// Saves manual account order.
#[tauri::command]
pub fn reorder_accounts(state: State<'_, AppState>, ordered_ids: Vec<i64>) -> Result<()> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    accounts::reorder_accounts(&mut conn, &ordered_ids)
}

/// Reveals an account secret and otpauth URI.
#[tauri::command]
pub fn reveal_secret(state: State<'_, AppState>, id: i64) -> Result<RevealedSecret> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    let account = accounts::get_account(&conn, id, true, dek.as_deref().map(|z| z.as_slice()))?;
    Ok(RevealedSecret {
        secret: account.secret.unwrap_or_default(),
        uri: account.uri.unwrap_or_default(),
    })
}

/// Generates a QR image for transferring one account without exposing its raw URI.
#[tauri::command]
pub fn get_account_qr(
    state: State<'_, AppState>,
    id: i64,
    format: AccountQrFormat,
) -> Result<AccountQrResult> {
    let conn = state.db.lock().expect("db mutex poisoned");
    let dek = state.dek();
    let account = accounts::get_account(
        &conn,
        id,
        true,
        dek.as_deref().map(|key| key.as_slice()),
    )?;
    let payload = match format {
        AccountQrFormat::GoogleMigration => exporters::google_migration::export(&account)?,
        AccountQrFormat::OtpAuth => account
            .uri
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| AppError::Export("账户缺少可迁移的 otpauth URI".to_string()))?
            .to_string(),
    };

    Ok(AccountQrResult {
        data_url: qr::encoder::encode_svg_data_url(&payload)?,
        format,
    })
}
