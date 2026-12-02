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
    enable_encryption_inner(conn, password, true)
}

#[cfg(test)]
pub(crate) fn enable_encryption_without_backup(conn: &mut Connection, password: &str) -> Result<Vec<u8>> {
    enable_encryption_inner(conn, password, false)
}

fn enable_encryption_inner(conn: &mut Connection, password: &str, create_backup: bool) -> Result<Vec<u8>> {
    if active_key(conn)?.is_some() {
        return Err(AppError::Validation("加密已启用".to_string()));
    }
    if create_backup {
        backup::create_backup(conn, None, "before-enable-encryption")?;
    }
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
    disable_encryption_inner(conn, dek, true)
}

#[cfg(test)]
pub(crate) fn disable_encryption_without_backup(conn: &mut Connection, dek: &[u8]) -> Result<()> {
    disable_encryption_inner(conn, dek, false)
}

fn disable_encryption_inner(conn: &mut Connection, dek: &[u8], create_backup: bool) -> Result<()> {
    let key = active_key(conn)?
        .ok_or_else(|| AppError::Validation("加密尚未启用".to_string()))?;
    if create_backup {
        backup::create_backup(conn, Some(dek), "before-disable-encryption")?;
    }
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
        .ok_or_else(|| AppError::Validation("加密尚未启用".to_string()))?;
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

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::*;
    use crate::db::migrations::run_migrations;
    use crate::db::repositories::accounts;
    use crate::domain::account::{AccountUpsert, OtpAlgorithm, OtpType};
    use crate::otp::base32::normalize_secret;

    const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";

    #[test]
    fn default_storage_keeps_secret_plaintext_when_encryption_is_disabled() {
        let mut conn = test_connection();
        let input = test_account();

        accounts::create_account(&mut conn, &input, None).unwrap();

        let stored: Option<String> = conn
            .query_row("SELECT secret_plain FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        let cipher: Option<Vec<u8>> = conn
            .query_row("SELECT secret_cipher FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        assert_eq!(stored.as_deref(), Some(normalize_secret(TEST_SECRET).as_str()));
        assert!(cipher.is_none());
    }

    #[test]
    fn encrypted_account_write_stores_secret_as_ciphertext() {
        let mut conn = test_connection();
        let dek = enable_encryption_without_backup(&mut conn, "correct horse battery staple").unwrap();

        accounts::create_account(&mut conn, &test_account(), Some(&dek)).unwrap();

        let plain: Option<String> = conn
            .query_row("SELECT secret_plain FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        let cipher: Vec<u8> = conn
            .query_row("SELECT secret_cipher FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        assert!(plain.is_none());
        assert_ne!(cipher, normalize_secret(TEST_SECRET).as_bytes());
        assert!(!cipher.is_empty());
    }

    #[test]
    fn wrong_master_password_fails_decryption_without_panic() {
        let mut conn = test_connection();
        let _dek = enable_encryption_without_backup(&mut conn, "right-password").unwrap();

        let error = unlock_dek(&conn, "wrong-password").unwrap_err();

        assert!(error.to_string().contains("解密失败"));
    }

    #[test]
    fn changing_master_password_rewraps_existing_encrypted_data() {
        let mut conn = test_connection();
        let dek = enable_encryption_without_backup(&mut conn, "old-password").unwrap();
        accounts::create_account(&mut conn, &test_account(), Some(&dek)).unwrap();

        change_encryption_password(&conn, &dek, "new-password").unwrap();

        assert!(unlock_dek(&conn, "old-password").is_err());
        let new_dek = unlock_dek(&conn, "new-password").unwrap().unwrap();
        let account = accounts::get_account(&conn, 1, true, Some(&new_dek)).unwrap();
        assert_eq!(account.secret.as_deref(), Some(normalize_secret(TEST_SECRET).as_str()));
    }

    #[test]
    fn disabling_encryption_writes_secret_back_as_plaintext() {
        let mut conn = test_connection();
        let dek = enable_encryption_without_backup(&mut conn, "password").unwrap();
        accounts::create_account(&mut conn, &test_account(), Some(&dek)).unwrap();

        disable_encryption_without_backup(&mut conn, &dek).unwrap();

        let plain: Option<String> = conn
            .query_row("SELECT secret_plain FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        let cipher: Option<Vec<u8>> = conn
            .query_row("SELECT secret_cipher FROM accounts WHERE id = 1", [], |row| row.get(0))
            .unwrap();
        assert_eq!(plain.as_deref(), Some(normalize_secret(TEST_SECRET).as_str()));
        assert!(cipher.is_none());
    }

    fn test_connection() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "foreign_keys", "ON").unwrap();
        run_migrations(&conn).unwrap();
        conn
    }

    fn test_account() -> AccountUpsert {
        AccountUpsert {
            service: "My2FAuth-Test".to_string(),
            account_name: "test@example.com".to_string(),
            otp_type: OtpType::Totp,
            secret: TEST_SECRET.to_string(),
            algorithm: OtpAlgorithm::Sha1,
            digits: 6,
            period: Some(30),
            counter: None,
            group_ids: Vec::new(),
            icon_id: None,
        }
    }
}
