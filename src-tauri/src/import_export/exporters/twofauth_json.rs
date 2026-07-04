//! 2FAuth-compatible JSON exporter.

use serde::Serialize;

use crate::domain::account::{AccountDetail, OtpType};
use crate::error::Result;

/// Exports accounts in the 2FAuth JSON format.
pub fn export(accounts: &[AccountDetail]) -> Result<String> {
    let data: Vec<_> = accounts
        .iter()
        .map(|account| ExportAccount {
            otp_type: match account.otp_type {
                OtpType::Steam => "steamtotp".to_string(),
                other => other.as_str().to_string(),
            },
            account: account.account_name.clone(),
            service: account.service.clone(),
            icon: None,
            icon_mime: None,
            icon_file: None,
            secret: account.secret.clone().unwrap_or_default(),
            digits: account.digits,
            algorithm: account.algorithm.as_str().to_string(),
            period: account.period,
            counter: account.counter,
            legacy_uri: account.uri.clone().unwrap_or_default(),
        })
        .collect();
    let root = ExportRoot {
        app: "My2FAuth_v0.1.0".to_string(),
        schema: 1,
        datetime: crate::desktop::paths::now_string(),
        data,
    };
    serde_json::to_string_pretty(&root).map_err(Into::into)
}

#[derive(Debug, Serialize)]
struct ExportRoot {
    app: String,
    schema: u32,
    datetime: String,
    data: Vec<ExportAccount>,
}

#[derive(Debug, Serialize)]
struct ExportAccount {
    otp_type: String,
    account: String,
    service: String,
    icon: Option<String>,
    icon_mime: Option<String>,
    icon_file: Option<String>,
    secret: String,
    digits: u32,
    algorithm: String,
    period: Option<u32>,
    counter: Option<u64>,
    legacy_uri: String,
}
