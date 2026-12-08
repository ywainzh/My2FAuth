//! otpauth URI parsing and building.

use url::Url;

use crate::domain::account::{AccountDraft, OtpAlgorithm, OtpType};
use crate::error::{AppError, Result};
use crate::otp::base32::normalize_secret;

/// Parses an otpauth URI into an account draft.
pub fn parse_otpauth_uri(uri: &str, otp_type_override: Option<OtpType>) -> Result<AccountDraft> {
    let trimmed = uri.trim().trim_start_matches('\u{feff}');
    if trimmed
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("steam://"))
    {
        let secret = &trimmed[8..];
        return Ok(AccountDraft {
            service: "Steam".to_string(),
            account_name: "Steam".to_string(),
            otp_type: OtpType::Steam,
            secret: normalize_secret(secret),
            algorithm: OtpAlgorithm::Sha1,
            digits: 5,
            period: Some(30),
            counter: None,
            uri: Some(trimmed.to_string()),
            icon_mime: None,
            icon_data: None,
        });
    }

    let parsed = Url::parse(trimmed)?;
    if !parsed.scheme().eq_ignore_ascii_case("otpauth") {
        return Err(AppError::Validation("URI 必须使用 otpauth://".to_string()));
    }

    let path_type = parsed.host_str().unwrap_or_default();
    let mut otp_type = match path_type.to_ascii_lowercase().as_str() {
        "totp" => OtpType::Totp,
        "hotp" => OtpType::Hotp,
        "steam" => OtpType::Steam,
        _ => return Err(AppError::Validation("不支持的 otpauth 类型".to_string())),
    };
    if let Some(override_type) = otp_type_override {
        otp_type = override_type;
    }

    let raw_label = parsed
        .path()
        .trim_start_matches('/')
        .split('/')
        .last()
        .unwrap_or_default();
    let label = urlencoding::decode(raw_label)
        .map_err(|error| AppError::Validation(format!("URI 标签无效：{error}")))?
        .trim()
        .to_string();

    let query: std::collections::HashMap<String, String> = parsed
        .query_pairs()
        .map(|(k, v)| (k.to_ascii_lowercase(), v.into_owned()))
        .collect();
    let issuer = query
        .get("issuer")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    if label.is_empty() && issuer.is_none() {
        return Err(AppError::Validation("otpauth URI 标签不能为空".to_string()));
    }

    let (parsed_service, parsed_account) = if label.is_empty() {
        let fallback = issuer.clone().unwrap_or_else(|| "未命名服务".to_string());
        (fallback.clone(), fallback)
    } else {
        split_label(&label, issuer.as_deref())
    };
    let service = issuer.unwrap_or(parsed_service);
    let account_name = if parsed_account.trim().is_empty() {
        service.clone()
    } else {
        parsed_account
    };

    let secret = query
        .get("secret")
        .map(|value| normalize_secret(value))
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation("otpauth URI 密钥不能为空".to_string()))?;
    let algorithm = OtpAlgorithm::parse_or_default(query.get("algorithm").map(String::as_str));
    let digits = query
        .get("digits")
        .and_then(|value| value.trim().parse::<u32>().ok())
        .unwrap_or(match otp_type {
            OtpType::Steam => 5,
            _ => 6,
        });
    let period = match otp_type {
        OtpType::Totp | OtpType::Steam => Some(
            query
                .get("period")
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or(30),
        ),
        OtpType::Hotp => None,
    };
    let counter = match otp_type {
        OtpType::Hotp => Some(
            query
                .get("counter")
                .and_then(|value| value.trim().parse::<u64>().ok())
                .unwrap_or(0),
        ),
        _ => None,
    };

    Ok(AccountDraft {
        service,
        account_name,
        otp_type,
        secret,
        algorithm,
        digits,
        period,
        counter,
        uri: Some(trimmed.to_string()),
        icon_mime: None,
        icon_data: None,
    })
}

/// Builds a standards-oriented otpauth URI from an account draft.
pub fn build_otpauth_uri(account: &AccountDraft) -> String {
    if account.otp_type == OtpType::Steam {
        return format!("otpauth://steam/Steam:{}?secret={}", encode(&account.account_name), trim_padding(&account.secret));
    }
    let kind = account.otp_type.as_str();
    let service = account.service.trim();
    let label = if service.is_empty() {
        account.account_name.clone()
    } else {
        format!("{service}:{}", account.account_name)
    };
    let mut url = format!(
        "otpauth://{}/{}?secret={}&algorithm={}&digits={}",
        kind,
        encode(&label),
        trim_padding(&account.secret),
        account.algorithm.as_str().to_ascii_uppercase(),
        account.digits
    );
    if !service.is_empty() {
        url.push_str(&format!("&issuer={}", encode(service)));
    }
    if let Some(period) = account.period {
        url.push_str(&format!("&period={period}"));
    }
    if let Some(counter) = account.counter {
        url.push_str(&format!("&counter={counter}"));
    }
    url
}

fn split_label(label: &str, issuer: Option<&str>) -> (String, String) {
    if let Some((separator_index, separator)) = label
        .char_indices()
        .find(|(_, character)| matches!(character, ':' | '：'))
    {
        let left = label[..separator_index].trim();
        let right = label[separator_index + separator.len_utf8()..].trim();
        let service = if left.is_empty() {
            issuer.unwrap_or("未知").to_string()
        } else {
            left.to_string()
        };
        let account = if right.is_empty() {
            service.clone()
        } else {
            right.to_string()
        };
        (service, account)
    } else {
        let service = issuer.unwrap_or(label).to_string();
        (service, label.to_string())
    }
}

fn encode(value: &str) -> String {
    urlencoding::encode(value).to_string()
}

fn trim_padding(secret: &str) -> String {
    secret.trim_end_matches('=').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_uri_unicode_without_panicking() {
        assert!(parse_otpauth_uri("这是无效的密钥链接", None).is_err());
    }

    #[test]
    fn parses_basic_totp_uri() {
        let draft = parse_otpauth_uri(
            "otpauth://totp/GitHub:octo?secret=JBSWY3DPEHPK3PXP&issuer=GitHub",
            None,
        )
        .unwrap();
        assert_eq!(draft.service, "GitHub");
        assert_eq!(draft.account_name, "octo");
        assert_eq!(draft.otp_type, OtpType::Totp);
    }
}
