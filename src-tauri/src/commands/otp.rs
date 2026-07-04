//! OTP generation commands and shared account generation helper.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;
use tauri::State;

use crate::db::repositories::accounts;
use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpCode, OtpType};
use crate::error::{AppError, Result};
use crate::otp::{generate_hotp, generate_steam_code, generate_totp, totp_expires_in};
use crate::state::AppState;

/// Generates an OTP from either a persisted account id or an account draft.
#[tauri::command]
pub fn generate_code(
    state: State<'_, AppState>,
    account_id: Option<i64>,
    draft: Option<AccountDraft>,
    at: Option<i64>,
) -> Result<OtpCode> {
    let timestamp = at.unwrap_or_else(current_timestamp);
    if let Some(id) = account_id {
        let mut conn = state.db.lock().expect("db mutex poisoned");
        let dek = state.dek();
        generate_for_account_mut(&mut conn, id, dek.as_deref().map(|z| z.as_slice()), timestamp)
    } else if let Some(draft) = draft {
        generate_for_draft(None, &draft, timestamp)
    } else {
        Err(AppError::Validation(
            "accountId or draft is required".to_string(),
        ))
    }
}

/// Generates an OTP for a persisted account without mutating HOTP counters.
pub fn generate_for_account(
    conn: &Connection,
    id: i64,
    dek: Option<&[u8]>,
) -> Result<OtpCode> {
    let row = accounts::find_account_row(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("account {id} not found")))?;
    let secret = accounts::row_secret(&row, dek)?;
    let draft = AccountDraft {
        service: row.service.clone(),
        account_name: row.account_name.clone(),
        otp_type: OtpType::parse(&row.otp_type).unwrap_or(OtpType::Totp),
        secret,
        algorithm: OtpAlgorithm::parse_or_default(Some(&row.algorithm)),
        digits: row.digits,
        period: row.period,
        counter: row.counter,
        uri: None,
        icon_mime: None,
        icon_data: None,
    };
    generate_for_draft(Some(id), &draft, current_timestamp())
}

fn generate_for_account_mut(
    conn: &mut Connection,
    id: i64,
    dek: Option<&[u8]>,
    timestamp: i64,
) -> Result<OtpCode> {
    let row = accounts::find_account_row(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("account {id} not found")))?;
    let secret = accounts::row_secret(&row, dek)?;
    let draft = AccountDraft {
        service: row.service.clone(),
        account_name: row.account_name.clone(),
        otp_type: OtpType::parse(&row.otp_type).unwrap_or(OtpType::Totp),
        secret,
        algorithm: OtpAlgorithm::parse_or_default(Some(&row.algorithm)),
        digits: row.digits,
        period: row.period,
        counter: row.counter,
        uri: None,
        icon_mime: None,
        icon_data: None,
    };
    let code = generate_for_draft(Some(id), &draft, timestamp)?;
    if draft.otp_type == OtpType::Hotp {
        if let Some(counter) = code.counter {
            accounts::update_counter(conn, id, counter)?;
        }
    }
    Ok(code)
}

fn generate_for_draft(account_id: Option<i64>, draft: &AccountDraft, timestamp: i64) -> Result<OtpCode> {
    match draft.otp_type {
        OtpType::Totp => {
            let period = draft.period.unwrap_or(30);
            let code = generate_totp(&draft.secret, timestamp, period, draft.digits, draft.algorithm)?;
            let next_code = generate_totp(
                &draft.secret,
                timestamp + i64::from(totp_expires_in(timestamp, period)) + 1,
                period,
                draft.digits,
                draft.algorithm,
            )?;
            Ok(OtpCode {
                account_id,
                otp_type: draft.otp_type,
                code,
                generated_at: timestamp,
                expires_in: Some(totp_expires_in(timestamp, period)),
                next_code: Some(next_code),
                counter: None,
            })
        }
        OtpType::Steam => {
            let code = generate_steam_code(&draft.secret, timestamp)?;
            Ok(OtpCode {
                account_id,
                otp_type: draft.otp_type,
                code,
                generated_at: timestamp,
                expires_in: Some(totp_expires_in(timestamp, 30)),
                next_code: Some(generate_steam_code(&draft.secret, timestamp + i64::from(totp_expires_in(timestamp, 30)) + 1)?),
                counter: None,
            })
        }
        OtpType::Hotp => {
            let counter = draft.counter.unwrap_or(0);
            let code = generate_hotp(&draft.secret, counter, draft.digits, draft.algorithm)?;
            Ok(OtpCode {
                account_id,
                otp_type: draft.otp_type,
                code,
                generated_at: timestamp,
                expires_in: None,
                next_code: None,
                counter: Some(counter + 1),
            })
        }
    }
}

fn current_timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}
