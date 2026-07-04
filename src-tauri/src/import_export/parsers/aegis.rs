//! Parser for Aegis plaintext vault JSON.

use serde_json::Value;

use crate::crypto::aead;
use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
use crate::domain::import::{ImportItemStatus, ImportOptions, ImportPreview, ImportPreviewItem};
use crate::error::{AppError, Result};
use crate::import_export::types::{Detection, ImportParser};
use crate::otp::base32::normalize_secret;

/// Parser for Aegis vault JSON.
pub struct AegisParser;

impl ImportParser for AegisParser {
    fn id(&self) -> &'static str {
        "aegis"
    }

    fn label(&self) -> &'static str {
        "Aegis"
    }

    fn detect(&self, input: &str) -> Detection {
        let Ok(json) = serde_json::from_str::<Value>(input) else {
            return Detection::none();
        };
        if json.get("db").and_then(Value::as_object).is_some() {
            Detection {
                confidence: 95,
                needs_password: false,
            }
        } else if json.get("db").and_then(Value::as_str).is_some()
            && json.get("header").is_some()
        {
            Detection {
                confidence: 95,
                needs_password: true,
            }
        } else {
            Detection::none()
        }
    }

    fn parse(&self, input: &str, options: &ImportOptions) -> Result<ImportPreview> {
        let mut json = serde_json::from_str::<Value>(input)?;
        if json.get("db").and_then(Value::as_str).is_some() {
            json = decrypt_aegis_vault(&json, options.password.as_deref())?;
        }
        let entries = json
            .pointer("/db/entries")
            .and_then(Value::as_array)
            .ok_or_else(|| AppError::Import("Aegis db.entries missing".to_string()))?;
        let items = entries
            .iter()
            .enumerate()
            .map(|(index, value)| match parse_entry(value) {
                Ok(account) => ImportPreviewItem {
                    index,
                    account: Some(account),
                    status: ImportItemStatus::Ready,
                    message: None,
                },
                Err(error) => ImportPreviewItem {
                    index,
                    account: None,
                    status: ImportItemStatus::Invalid,
                    message: Some(error.to_string()),
                },
            })
            .collect();
        Ok(ImportPreview {
            format: self.id().to_string(),
            label: self.label().to_string(),
            items,
        })
    }
}

fn decrypt_aegis_vault(json: &Value, password: Option<&str>) -> Result<Value> {
    let password = password.ok_or_else(|| {
        AppError::Import("Aegis encrypted vault requires a password".to_string())
    })?;
    let db_cipher = json
        .get("db")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Import("Aegis encrypted db missing".to_string()))?;
    let slots = json
        .pointer("/header/slots")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::Import("Aegis encrypted slots missing".to_string()))?;

    for slot in slots {
        let Some(slot_type) = slot.get("type").and_then(Value::as_u64) else {
            continue;
        };
        if slot_type != 1 {
            continue;
        }
        if let Ok(raw_key) = derive_aegis_raw_key(slot, password) {
            if let Ok(dek) = decrypt_aegis_slot_key(slot, &raw_key) {
                if let Ok(plain) = decrypt_aegis_db(json, db_cipher, &dek) {
                    return serde_json::from_slice(&plain).map_err(Into::into);
                }
            }
        }
    }
    Err(AppError::Import(
        "Aegis encrypted vault could not be decrypted with the provided password".to_string(),
    ))
}

fn derive_aegis_raw_key(slot: &Value, password: &str) -> Result<Vec<u8>> {
    let salt = decode_b64_field(slot, "salt")?;
    let n = slot
        .get("n")
        .or_else(|| slot.pointer("/key_params/n"))
        .and_then(Value::as_u64)
        .unwrap_or(32_768);
    let r = slot
        .get("r")
        .or_else(|| slot.pointer("/key_params/r"))
        .and_then(Value::as_u64)
        .unwrap_or(8);
    let p = slot
        .get("p")
        .or_else(|| slot.pointer("/key_params/p"))
        .and_then(Value::as_u64)
        .unwrap_or(1);
    let log_n = (u64::BITS - (n.max(2) - 1).leading_zeros() - 1) as u8;
    let params = scrypt::Params::new(log_n, r as u32, p as u32, 32)
        .map_err(|error| AppError::Crypto(format!("invalid Aegis scrypt params: {error}")))?;
    let mut output = vec![0_u8; 32];
    scrypt::scrypt(password.as_bytes(), &salt, &params, &mut output)
        .map_err(|error| AppError::Crypto(format!("Aegis scrypt failed: {error}")))?;
    Ok(output)
}

fn decrypt_aegis_slot_key(slot: &Value, raw_key: &[u8]) -> Result<Vec<u8>> {
    let key_cipher = decode_b64_any(slot, &["key", "encrypted_key"])?;
    let nonce = decode_b64_any(slot, &["key_nonce", "nonce"])?;
    aead::decrypt(raw_key, &key_cipher, &nonce, b"")
}

fn decrypt_aegis_db(json: &Value, db_cipher: &str, dek: &[u8]) -> Result<Vec<u8>> {
    let cipher = decode_b64(db_cipher)?;
    let nonce = decode_b64_any(json, &["nonce", "db_nonce"])
        .or_else(|_| decode_b64_any(&json["header"], &["nonce", "db_nonce"]))?;
    aead::decrypt(dek, &cipher, &nonce, b"")
}

fn decode_b64_field(value: &Value, field: &str) -> Result<Vec<u8>> {
    let text = value
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Import(format!("Aegis {field} missing")))?;
    decode_b64(text)
}

fn decode_b64_any(value: &Value, fields: &[&str]) -> Result<Vec<u8>> {
    for field in fields {
        if let Some(text) = value.get(*field).and_then(Value::as_str) {
            return decode_b64(text);
        }
    }
    Err(AppError::Import(format!(
        "Aegis field missing: {}",
        fields.join("/")
    )))
}

fn decode_b64(text: &str) -> Result<Vec<u8>> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(text))
        .map_err(Into::into)
}

fn parse_entry(value: &Value) -> Result<AccountDraft> {
    let type_text = value.get("type").and_then(Value::as_str).unwrap_or("totp");
    let otp_type = match type_text {
        "hotp" => OtpType::Hotp,
        "steam" => OtpType::Steam,
        _ => OtpType::Totp,
    };
    let info = value
        .get("info")
        .and_then(Value::as_object)
        .ok_or_else(|| AppError::Import("Aegis info missing".to_string()))?;
    let secret = info
        .get("secret")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Import("Aegis secret missing".to_string()))?;
    let algorithm = OtpAlgorithm::parse_or_default(info.get("algo").and_then(Value::as_str));
    let icon_mime = value.get("icon_mime").and_then(Value::as_str).map(ToString::to_string);
    let icon_data = value.get("icon").and_then(Value::as_str).map(ToString::to_string);
    Ok(AccountDraft {
        service: value
            .get("issuer")
            .and_then(Value::as_str)
            .unwrap_or("Imported")
            .to_string(),
        account_name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Account")
            .to_string(),
        otp_type,
        secret: normalize_secret(secret),
        algorithm,
        digits: info.get("digits").and_then(Value::as_u64).unwrap_or(6) as u32,
        period: info.get("period").and_then(Value::as_u64).map(|v| v as u32),
        counter: info.get("counter").and_then(Value::as_u64),
        uri: None,
        icon_mime,
        icon_data,
    })
}
