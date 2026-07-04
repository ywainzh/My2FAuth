//! Repository for wrapped encryption keys and encryption migration.

use rusqlite::{params, Connection, OptionalExtension};

use crate::crypto::field_crypto::{decrypt_field, encrypt_field};
use crate::crypto::key_store::{create_wrapped_dek, rewrap_dek, unwrap_dek, CryptoKeyMaterial};
use crate::db::models::CryptoKeyRow;
use crate::desktop::backup;
use crate::desktop::paths::now_string;
use crate::error::{AppError, Result};

/// Loads the active encryption key row.
pub fn active_key(conn: &Connection) -> Result<Option<CryptoKeyRow>> {
    conn.query_row(
        "SELECT id, kdf_algorithm, kdf_params_json, salt, dek_cipher, dek_nonce, enabled
         FROM crypto_keys WHERE enabled = 1 ORDER BY id DESC LIMIT 1",
        [],
        |row| {
            Ok(CryptoKeyRow {
                id: row.get(0)?,
                kdf_algorithm: row.get(1)?,
                kdf_params_json: row.get(2)?,
                salt: row.get(3)?,
                dek_cipher: row.get(4)?,
                dek_nonce: row.get(5)?,
                enabled: row.get::<_, i64>(6)? == 1,
            })
        },
    )
    .optional()
    .map_err(Into::into)
}

/// Enables encryption at rest and returns the in-memory DEK.
pub fn enable_encryption(conn: &mut Connection, password: &str) -> Result<Vec<u8>> {
    if active_key(conn)?.is_some() {
        return Err(AppError::Validation("encryption is already enabled".to_string()));
    }
    backup::create_backup(conn, "before-enable-encryption")?;
    let (dek, material) = create_wrapped_dek(password)?;
    let tx = conn.transaction()?;
    insert_key_material(&tx, &material, true)?;

    let mut stmt = tx.prepare(
        "SELECT id, secret_plain, legacy_uri_plain FROM accounts WHERE secret_plain IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    drop(stmt);

    for (id, secret, uri) in rows {
        let (secret_cipher, secret_nonce) = encrypt_field(&dek, "accounts", id, "secret", &secret)?;
        let legacy_uri = uri.unwrap_or_default();
        let (uri_cipher, uri_nonce) =
            encrypt_field(&dek, "accounts", id, "legacy_uri", &legacy_uri)?;
        tx.execute(
            "UPDATE accounts
             SET secret_plain = NULL, secret_cipher = ?1, secret_nonce = ?2,
                 legacy_uri_plain = NULL, legacy_uri_cipher = ?3, legacy_uri_nonce = ?4
             WHERE id = ?5",
            params![secret_cipher, secret_nonce, uri_cipher, uri_nonce, id],
        )?;
    }
    tx.commit()?;
    Ok(dek)
}

/// Disables encryption at rest and writes secrets back as plain local data.
pub fn disable_encryption(conn: &mut Connection, dek: &[u8]) -> Result<()> {
    let key = active_key(conn)?
        .ok_or_else(|| AppError::Validation("encryption is not enabled".to_string()))?;
    backup::create_backup(conn, "before-disable-encryption")?;
    let tx = conn.transaction()?;
    let mut stmt = tx.prepare(
        "SELECT id, secret_cipher, secret_nonce, legacy_uri_cipher, legacy_uri_nonce
         FROM accounts WHERE secret_cipher IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Vec<u8>>(1)?,
                row.get::<_, Vec<u8>>(2)?,
                row.get::<_, Option<Vec<u8>>>(3)?,
                row.get::<_, Option<Vec<u8>>>(4)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    drop(stmt);
    for (id, secret_cipher, secret_nonce, uri_cipher, uri_nonce) in rows {
        let secret = decrypt_field(dek, "accounts", id, "secret", &secret_cipher, &secret_nonce)?;
        let uri = match (uri_cipher, uri_nonce) {
            (Some(cipher), Some(nonce)) => decrypt_field(dek, "accounts", id, "legacy_uri", &cipher, &nonce)?,
            _ => String::new(),
        };
        tx.execute(
            "UPDATE accounts
             SET secret_plain = ?1, secret_cipher = NULL, secret_nonce = NULL,
                 legacy_uri_plain = ?2, legacy_uri_cipher = NULL, legacy_uri_nonce = NULL
             WHERE id = ?3",
            params![secret, uri, id],
        )?;
    }
    tx.execute(
        "UPDATE crypto_keys SET enabled = 0, updated_at = ?1 WHERE id = ?2",
        params![now_string(), key.id],
    )?;
    tx.commit()?;
    Ok(())
}

/// Unlocks and returns the active DEK.
pub fn unlock_dek(conn: &Connection, password: &str) -> Result<Option<Vec<u8>>> {
    active_key(conn)?
        .map(|row| unwrap_dek(password, &row))
        .transpose()
}

/// Rewraps the active DEK with a new password.
pub fn change_encryption_password(conn: &Connection, dek: &[u8], new_password: &str) -> Result<()> {
    let key = active_key(conn)?
        .ok_or_else(|| AppError::Validation("encryption is not enabled".to_string()))?;
    let material = rewrap_dek(new_password, dek)?;
    conn.execute(
        "UPDATE crypto_keys
         SET kdf_algorithm = ?1, kdf_params_json = ?2, salt = ?3,
             dek_cipher = ?4, dek_nonce = ?5, updated_at = ?6
         WHERE id = ?7",
        params![
            material.kdf_algorithm,
            material.kdf_params_json,
            material.salt,
            material.dek_cipher,
            material.dek_nonce,
            now_string(),
            key.id
        ],
    )?;
    Ok(())
}

fn insert_key_material(conn: &Connection, material: &CryptoKeyMaterial, enabled: bool) -> Result<()> {
    let now = now_string();
    conn.execute(
        "INSERT INTO crypto_keys(
            kdf_algorithm, kdf_params_json, salt, dek_cipher, dek_nonce, enabled, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            material.kdf_algorithm,
            material.kdf_params_json,
            material.salt,
            material.dek_cipher,
            material.dek_nonce,
            enabled,
            now,
            now
        ],
    )?;
    Ok(())
}
