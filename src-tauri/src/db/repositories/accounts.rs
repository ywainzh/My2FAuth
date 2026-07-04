//! Account repository with field-level secret encryption support.

use rusqlite::{params, Connection, OptionalExtension};

use crate::crypto::field_crypto::{decrypt_field, encrypt_field};
use crate::db::models::AccountRow;
use crate::desktop::paths::now_string;
use crate::domain::account::{
    AccountDetail, AccountDraft, AccountSummary, AccountUpsert, OtpAlgorithm, OtpCode, OtpType,
};
use crate::error::{AppError, Result};
use crate::otp::base32::normalize_secret;
use crate::otp::uri::build_otpauth_uri;

/// Lists account summaries, optionally filtered by group and search text.
pub fn list_accounts(
    conn: &Connection,
    group_id: Option<i64>,
    search: Option<&str>,
) -> Result<Vec<AccountSummary>> {
    let mut sql = String::from(
        "SELECT a.id, a.otp_type, a.service, a.account_name, a.algorithm, a.digits,
                a.period, a.counter, a.secret_plain, a.secret_cipher, a.secret_nonce,
                a.legacy_uri_plain, a.legacy_uri_cipher, a.legacy_uri_nonce, a.icon_id,
                a.order_index, a.created_at, a.updated_at
         FROM accounts a",
    );
    if group_id.is_some() {
        sql.push_str(" INNER JOIN account_group_assignments ag ON ag.account_id = a.id");
    }
    let mut clauses = Vec::new();
    if group_id.is_some() {
        clauses.push("ag.group_id = ?".to_string());
    }
    if search.is_some() {
        clauses.push("(lower(a.service) LIKE lower(?) OR lower(a.account_name) LIKE lower(?))".to_string());
    }
    if !clauses.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&clauses.join(" AND "));
    }
    sql.push_str(" ORDER BY a.order_index ASC, a.id ASC");

    let rows = match (group_id, search) {
        (Some(group_id), Some(search)) => {
            let pattern = format!("%{search}%");
            query_account_rows(conn, &sql, &[&group_id, &pattern, &pattern])?
        }
        (Some(group_id), None) => query_account_rows(conn, &sql, &[&group_id])?,
        (None, Some(search)) => {
            let pattern = format!("%{search}%");
            query_account_rows(conn, &sql, &[&pattern, &pattern])?
        }
        (None, None) => query_account_rows(conn, &sql, &[])?,
    };

    rows.into_iter()
        .map(|row| {
            let group_ids = account_group_ids(conn, row.id)?;
            Ok(row_to_summary(row, group_ids, None))
        })
        .collect()
}

/// Counts all stored accounts.
pub fn count_accounts(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM accounts", [], |row| row.get(0))
        .map_err(Into::into)
}

/// Returns a full account detail by id.
pub fn get_account(
    conn: &Connection,
    id: i64,
    include_secret: bool,
    dek: Option<&[u8]>,
) -> Result<AccountDetail> {
    let row = find_account_row(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("account {id} not found")))?;
    let group_ids = account_group_ids(conn, id)?;
    row_to_detail(row, group_ids, include_secret, dek)
}

/// Finds a persisted account row by id.
pub fn find_account_row(conn: &Connection, id: i64) -> Result<Option<AccountRow>> {
    conn.query_row(
        "SELECT id, otp_type, service, account_name, algorithm, digits, period, counter,
                secret_plain, secret_cipher, secret_nonce, legacy_uri_plain, legacy_uri_cipher,
                legacy_uri_nonce, icon_id, order_index, created_at, updated_at
         FROM accounts WHERE id = ?1",
        params![id],
        map_account_row,
    )
    .optional()
    .map_err(Into::into)
}

/// Creates a new account and assigns groups.
pub fn create_account(
    conn: &mut Connection,
    input: &AccountUpsert,
    encryption_dek: Option<&[u8]>,
) -> Result<AccountDetail> {
    validate_upsert(input)?;
    let tx = conn.transaction()?;
    let now = now_string();
    let order_index = next_order_index(&tx)?;
    let legacy_uri = build_otpauth_uri(&draft_from_upsert(input));
    if let Some(dek) = encryption_dek {
        let (placeholder_cipher, placeholder_nonce) =
            encrypt_field(dek, "accounts", 0, "secret", "")?;
        let (placeholder_uri_cipher, placeholder_uri_nonce) =
            encrypt_field(dek, "accounts", 0, "legacy_uri", "")?;
        tx.execute(
            "INSERT INTO accounts(
                otp_type, service, account_name, algorithm, digits, period, counter,
                secret_cipher, secret_nonce, legacy_uri_cipher, legacy_uri_nonce,
                icon_id, order_index, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                input.otp_type.as_str(),
                input.service.trim(),
                input.account_name.trim(),
                input.algorithm.as_str(),
                normalized_digits(input),
                normalized_period(input),
                normalized_counter(input),
                placeholder_cipher,
                placeholder_nonce,
                placeholder_uri_cipher,
                placeholder_uri_nonce,
                input.icon_id,
                order_index,
                now,
                now,
            ],
        )?;
        let id = tx.last_insert_rowid();
        let secret = normalize_secret(&input.secret);
        let (secret_cipher, secret_nonce) = encrypt_field(dek, "accounts", id, "secret", &secret)?;
        let (legacy_uri_cipher, legacy_uri_nonce) =
            encrypt_field(dek, "accounts", id, "legacy_uri", &legacy_uri)?;
        tx.execute(
            "UPDATE accounts
             SET secret_cipher = ?1, secret_nonce = ?2,
                 legacy_uri_cipher = ?3, legacy_uri_nonce = ?4
             WHERE id = ?5",
            params![secret_cipher, secret_nonce, legacy_uri_cipher, legacy_uri_nonce, id],
        )?;
        set_account_groups(&tx, id, &input.group_ids)?;
        tx.commit()?;
        get_account(conn, id, true, Some(dek))
    } else {
        tx.execute(
            "INSERT INTO accounts(
                otp_type, service, account_name, algorithm, digits, period, counter,
                secret_plain, legacy_uri_plain, icon_id, order_index, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                input.otp_type.as_str(),
                input.service.trim(),
                input.account_name.trim(),
                input.algorithm.as_str(),
                normalized_digits(input),
                normalized_period(input),
                normalized_counter(input),
                normalize_secret(&input.secret),
                legacy_uri,
                input.icon_id,
                order_index,
                now,
                now,
            ],
        )?;
        let id = tx.last_insert_rowid();
        set_account_groups(&tx, id, &input.group_ids)?;
        tx.commit()?;
        get_account(conn, id, true, None)
    }
}

/// Updates an existing account and group assignments.
pub fn update_account(
    conn: &mut Connection,
    id: i64,
    input: &AccountUpsert,
    encryption_dek: Option<&[u8]>,
) -> Result<AccountDetail> {
    validate_upsert(input)?;
    if find_account_row(conn, id)?.is_none() {
        return Err(AppError::NotFound(format!("account {id} not found")));
    }
    let tx = conn.transaction()?;
    let now = now_string();
    let legacy_uri = build_otpauth_uri(&draft_from_upsert(input));
    if let Some(dek) = encryption_dek {
        let secret = normalize_secret(&input.secret);
        let (secret_cipher, secret_nonce) = encrypt_field(dek, "accounts", id, "secret", &secret)?;
        let (legacy_uri_cipher, legacy_uri_nonce) =
            encrypt_field(dek, "accounts", id, "legacy_uri", &legacy_uri)?;
        tx.execute(
            "UPDATE accounts
             SET otp_type = ?1, service = ?2, account_name = ?3, algorithm = ?4, digits = ?5,
                 period = ?6, counter = ?7, secret_plain = NULL, secret_cipher = ?8,
                 secret_nonce = ?9, legacy_uri_plain = NULL, legacy_uri_cipher = ?10,
                 legacy_uri_nonce = ?11, icon_id = ?12, updated_at = ?13
             WHERE id = ?14",
            params![
                input.otp_type.as_str(),
                input.service.trim(),
                input.account_name.trim(),
                input.algorithm.as_str(),
                normalized_digits(input),
                normalized_period(input),
                normalized_counter(input),
                secret_cipher,
                secret_nonce,
                legacy_uri_cipher,
                legacy_uri_nonce,
                input.icon_id,
                now,
                id,
            ],
        )?;
        set_account_groups(&tx, id, &input.group_ids)?;
        tx.commit()?;
        get_account(conn, id, true, Some(dek))
    } else {
        tx.execute(
            "UPDATE accounts
             SET otp_type = ?1, service = ?2, account_name = ?3, algorithm = ?4, digits = ?5,
                 period = ?6, counter = ?7, secret_plain = ?8, secret_cipher = NULL,
                 secret_nonce = NULL, legacy_uri_plain = ?9, legacy_uri_cipher = NULL,
                 legacy_uri_nonce = NULL, icon_id = ?10, updated_at = ?11
             WHERE id = ?12",
            params![
                input.otp_type.as_str(),
                input.service.trim(),
                input.account_name.trim(),
                input.algorithm.as_str(),
                normalized_digits(input),
                normalized_period(input),
                normalized_counter(input),
                normalize_secret(&input.secret),
                legacy_uri,
                input.icon_id,
                now,
                id,
            ],
        )?;
        set_account_groups(&tx, id, &input.group_ids)?;
        tx.commit()?;
        get_account(conn, id, true, None)
    }
}

/// Deletes accounts by ids.
pub fn delete_accounts(conn: &mut Connection, ids: &[i64]) -> Result<()> {
    let tx = conn.transaction()?;
    for id in ids {
        tx.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
    }
    tx.commit()?;
    Ok(())
}

/// Persists the manual account order.
pub fn reorder_accounts(conn: &mut Connection, ordered_ids: &[i64]) -> Result<()> {
    let tx = conn.transaction()?;
    for (index, id) in ordered_ids.iter().enumerate() {
        tx.execute(
            "UPDATE accounts SET order_index = ?1, updated_at = ?2 WHERE id = ?3",
            params![index as i64, now_string(), id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Updates the HOTP counter for a persisted account.
pub fn update_counter(conn: &Connection, id: i64, counter: u64) -> Result<()> {
    conn.execute(
        "UPDATE accounts SET counter = ?1, updated_at = ?2 WHERE id = ?3",
        params![counter, now_string(), id],
    )?;
    Ok(())
}

/// Returns the decrypted secret for a row.
pub fn row_secret(row: &AccountRow, dek: Option<&[u8]>) -> Result<String> {
    if let Some(secret) = &row.secret_plain {
        return Ok(secret.clone());
    }
    let dek = dek.ok_or_else(|| AppError::Authentication("app is locked".to_string()))?;
    let cipher = row
        .secret_cipher
        .as_deref()
        .ok_or_else(|| AppError::Crypto("missing encrypted secret".to_string()))?;
    let nonce = row
        .secret_nonce
        .as_deref()
        .ok_or_else(|| AppError::Crypto("missing secret nonce".to_string()))?;
    decrypt_field(dek, "accounts", row.id, "secret", cipher, nonce)
}

/// Returns the decrypted legacy URI for a row.
pub fn row_uri(row: &AccountRow, dek: Option<&[u8]>) -> Result<String> {
    if let Some(uri) = &row.legacy_uri_plain {
        return Ok(uri.clone());
    }
    let dek = dek.ok_or_else(|| AppError::Authentication("app is locked".to_string()))?;
    let cipher = row
        .legacy_uri_cipher
        .as_deref()
        .ok_or_else(|| AppError::Crypto("missing encrypted URI".to_string()))?;
    let nonce = row
        .legacy_uri_nonce
        .as_deref()
        .ok_or_else(|| AppError::Crypto("missing URI nonce".to_string()))?;
    decrypt_field(dek, "accounts", row.id, "legacy_uri", cipher, nonce)
}

/// Finds an existing duplicate account id by stable identity.
pub fn find_duplicate(conn: &Connection, draft: &AccountDraft) -> Result<Option<i64>> {
    conn.query_row(
        "SELECT id FROM accounts
         WHERE lower(service) = lower(?1)
           AND lower(account_name) = lower(?2)
           AND otp_type = ?3
         ORDER BY id ASC LIMIT 1",
        params![draft.service, draft.account_name, draft.otp_type.as_str()],
        |row| row.get(0),
    )
    .optional()
    .map_err(Into::into)
}

fn query_account_rows(
    conn: &Connection,
    sql: &str,
    values: &[&dyn rusqlite::ToSql],
) -> Result<Vec<AccountRow>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(values, map_account_row)?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn map_account_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AccountRow> {
    Ok(AccountRow {
        id: row.get(0)?,
        otp_type: row.get(1)?,
        service: row.get(2)?,
        account_name: row.get(3)?,
        algorithm: row.get(4)?,
        digits: row.get::<_, u32>(5)?,
        period: row.get(6)?,
        counter: row.get(7)?,
        secret_plain: row.get(8)?,
        secret_cipher: row.get(9)?,
        secret_nonce: row.get(10)?,
        legacy_uri_plain: row.get(11)?,
        legacy_uri_cipher: row.get(12)?,
        legacy_uri_nonce: row.get(13)?,
        icon_id: row.get(14)?,
        order_index: row.get(15)?,
        created_at: row.get(16)?,
        updated_at: row.get(17)?,
    })
}

fn row_to_detail(
    row: AccountRow,
    group_ids: Vec<i64>,
    include_secret: bool,
    dek: Option<&[u8]>,
) -> Result<AccountDetail> {
    let secret = if include_secret {
        Some(row_secret(&row, dek)?)
    } else {
        None
    };
    let uri = if include_secret {
        Some(row_uri(&row, dek)?)
    } else {
        None
    };
    Ok(AccountDetail {
        id: row.id,
        service: row.service,
        account_name: row.account_name,
        otp_type: OtpType::parse(&row.otp_type)
            .ok_or_else(|| AppError::Otp(format!("unsupported otp type {}", row.otp_type)))?,
        algorithm: OtpAlgorithm::parse_or_default(Some(&row.algorithm)),
        digits: row.digits,
        period: row.period,
        counter: row.counter,
        secret,
        uri,
        group_ids,
        icon_id: row.icon_id,
        order_index: row.order_index,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn row_to_summary(row: AccountRow, group_ids: Vec<i64>, otp: Option<OtpCode>) -> AccountSummary {
    AccountSummary {
        id: row.id,
        service: row.service,
        account_name: row.account_name,
        otp_type: OtpType::parse(&row.otp_type).unwrap_or(OtpType::Totp),
        algorithm: OtpAlgorithm::parse_or_default(Some(&row.algorithm)),
        digits: row.digits,
        period: row.period,
        group_ids,
        icon_id: row.icon_id,
        order_index: row.order_index,
        otp,
    }
}

fn account_group_ids(conn: &Connection, account_id: i64) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT group_id FROM account_group_assignments WHERE account_id = ?1 ORDER BY group_id",
    )?;
    let rows = stmt.query_map(params![account_id], |row| row.get(0))?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn set_account_groups(conn: &Connection, account_id: i64, group_ids: &[i64]) -> Result<()> {
    conn.execute(
        "DELETE FROM account_group_assignments WHERE account_id = ?1",
        params![account_id],
    )?;
    let now = now_string();
    for group_id in group_ids {
        conn.execute(
            "INSERT OR IGNORE INTO account_group_assignments(account_id, group_id, created_at)
             VALUES (?1, ?2, ?3)",
            params![account_id, group_id, now],
        )?;
    }
    Ok(())
}

fn next_order_index(conn: &Connection) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(MAX(order_index), -1) + 1 FROM accounts",
        [],
        |row| row.get(0),
    )
    .map_err(Into::into)
}

fn validate_upsert(input: &AccountUpsert) -> Result<()> {
    if input.service.trim().is_empty() {
        return Err(AppError::Validation("service is required".to_string()));
    }
    if input.account_name.trim().is_empty() {
        return Err(AppError::Validation("account name is required".to_string()));
    }
    if input.secret.trim().is_empty() {
        return Err(AppError::Validation("secret is required".to_string()));
    }
    Ok(())
}

fn normalized_digits(input: &AccountUpsert) -> u32 {
    match input.otp_type {
        OtpType::Steam => 5,
        _ => input.digits.max(1),
    }
}

fn normalized_period(input: &AccountUpsert) -> Option<u32> {
    match input.otp_type {
        OtpType::Totp | OtpType::Steam => Some(input.period.unwrap_or(30)),
        OtpType::Hotp => None,
    }
}

fn normalized_counter(input: &AccountUpsert) -> Option<u64> {
    match input.otp_type {
        OtpType::Hotp => Some(input.counter.unwrap_or(0)),
        _ => None,
    }
}

fn draft_from_upsert(input: &AccountUpsert) -> AccountDraft {
    AccountDraft {
        service: input.service.trim().to_string(),
        account_name: input.account_name.trim().to_string(),
        otp_type: input.otp_type,
        secret: normalize_secret(&input.secret),
        algorithm: input.algorithm,
        digits: normalized_digits(input),
        period: normalized_period(input),
        counter: normalized_counter(input),
        uri: None,
        icon_mime: None,
        icon_data: None,
    }
}
