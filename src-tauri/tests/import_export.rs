use base64::Engine;
use my2fauth_lib::domain::account::{AccountDetail, OtpAlgorithm, OtpType};
use my2fauth_lib::domain::import::{ImportInput, ImportOptions};
use my2fauth_lib::import_export::exporters::twofauth_json;
use my2fauth_lib::import_export::parsers::google_migration::google_auth;
use my2fauth_lib::import_export::registry;
use my2fauth_lib::otp::base32::decode_secret;
use prost::Message;

const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";
const TEST_URI: &str = "otpauth://totp/My2FAuth-Test:test%40example.com?secret=STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH&issuer=My2FAuth-Test&period=30&digits=6";

#[test]
fn twofauth_json_export_import_round_trip_preserves_account_fields() {
    let exported = twofauth_json::export(&[test_account_detail()]).unwrap();
    let preview = registry::parse_import(
        &ImportInput {
            path: None,
            payload: Some(exported),
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "twofauth_json");
    assert_eq!(preview.items.len(), 1);
    let account = preview.items[0].account.as_ref().unwrap();
    assert_eq!(account.service, "My2FAuth-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.otp_type, OtpType::Totp);
    assert_eq!(account.algorithm, OtpAlgorithm::Sha1);
    assert_eq!(account.digits, 6);
    assert_eq!(account.period, Some(30));
    assert_eq!(account.counter, None);
    assert_eq!(account.secret, TEST_SECRET);
    assert_eq!(account.uri.as_deref(), Some(TEST_URI));
}

#[test]
fn google_authenticator_migration_protobuf_parses_test_account() {
    let payload = google_auth::Payload {
        otp_parameters: vec![google_auth::payload::OtpParameters {
            secret: decode_secret(TEST_SECRET).unwrap(),
            name: "My2FAuth-Test:test@example.com".to_string(),
            issuer: "My2FAuth-Test".to_string(),
            algorithm: google_auth::payload::Algorithm::Sha1 as i32,
            digits: google_auth::payload::DigitCount::Six as i32,
            r#type: google_auth::payload::OtpType::Totp as i32,
            counter: 0,
            period: 30,
        }],
        version: 1,
        batch_size: 1,
        batch_index: 0,
        batch_id: 1,
    };
    let data = base64::engine::general_purpose::STANDARD.encode(payload.encode_to_vec());
    let uri = format!(
        "otpauth-migration://offline?data={}",
        urlencoding::encode(&data)
    );

    let preview = registry::parse_import(
        &ImportInput {
            path: None,
            payload: Some(uri),
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "google_migration");
    assert_eq!(preview.items.len(), 1);
    let account = preview.items[0].account.as_ref().unwrap();
    assert_eq!(account.service, "My2FAuth-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.otp_type, OtpType::Totp);
    assert_eq!(account.algorithm, OtpAlgorithm::Sha1);
    assert_eq!(account.digits, 6);
    assert_eq!(account.period, Some(30));
    assert_eq!(account.secret, TEST_SECRET);
}

#[test]
fn aegis_plaintext_fixture_parses_test_account() {
    let preview = parse_fixture(include_str!("fixtures/import/aegis_plain.json"));

    assert_eq!(preview.format, "aegis");
    let account = preview.items[0].account.as_ref().unwrap();
    assert_eq!(account.service, "My2FAuth-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.secret, TEST_SECRET);
    assert_eq!(account.period, Some(30));
}

#[test]
fn authy_local_export_fixture_parses_test_account() {
    let preview = parse_fixture(include_str!("fixtures/import/authy_export.json"));

    assert_eq!(preview.format, "authy");
    let account = preview.items[0].account.as_ref().unwrap();
    assert_eq!(account.service, "My2FAuth-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.secret, TEST_SECRET);
    assert_eq!(account.period, Some(30));
}

#[test]
fn freeotp_fixture_parses_test_account() {
    let preview = parse_fixture(include_str!("fixtures/import/freeotp.json"));

    assert_eq!(preview.format, "freeotp");
    let account = preview.items[0].account.as_ref().unwrap();
    assert_eq!(account.service, "My2FAuth-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.secret, TEST_SECRET);
    assert_eq!(account.period, Some(30));
}

fn parse_fixture(payload: &str) -> my2fauth_lib::domain::import::ImportPreview {
    registry::parse_import(
        &ImportInput {
            path: None,
            payload: Some(payload.to_string()),
        },
        &ImportOptions::default(),
    )
    .unwrap()
}

fn test_account_detail() -> AccountDetail {
    AccountDetail {
        id: 1,
        service: "My2FAuth-Test".to_string(),
        account_name: "test@example.com".to_string(),
        otp_type: OtpType::Totp,
        algorithm: OtpAlgorithm::Sha1,
        digits: 6,
        period: Some(30),
        counter: None,
        secret: Some(TEST_SECRET.to_string()),
        uri: Some(TEST_URI.to_string()),
        group_ids: Vec::new(),
        icon_id: None,
        order_index: 0,
        created_at: "2026-07-04T00:00:00Z".to_string(),
        updated_at: "2026-07-04T00:00:00Z".to_string(),
    }
}
