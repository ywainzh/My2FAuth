//! Plain otpauth URI list exporter.

use crate::domain::account::AccountDetail;

/// Exports accounts as newline-separated otpauth URIs.
pub fn export(accounts: &[AccountDetail]) -> String {
    accounts
        .iter()
        .filter_map(|account| account.uri.clone())
        .collect::<Vec<_>>()
        .join("\n")
}
