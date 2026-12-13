use std::fs;

use base64::Engine;
use image::Luma;
use vaultick_lib::domain::account::{AccountDetail, OtpAlgorithm, OtpType};
use vaultick_lib::domain::import::{ImportInput, ImportOptions};
use vaultick_lib::import_export::exporters::twofauth_json;
use vaultick_lib::import_export::parsers::google_migration::google_auth;
use vaultick_lib::import_export::registry;
use vaultick_lib::otp::base32::decode_secret;
use prost::Message;
use qrcode::QrCode;

const TEST_SECRET: &str = "STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH";
const TEST_URI: &str = "otpauth://totp/Vaultick-Test:test%40example.com?secret=STXDYFJNRFPLPZWK6XGDAKM34RY4AHTH&issuer=Vaultick-Test&period=30&digits=6";

#[test]
fn legacy_my2fauth_json_backup_remains_importable_after_rebranding() {
    let exported = twofauth_json::export(&[test_account_detail()]).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&exported).unwrap();
    json["app"] = serde_json::json!("My2FAuth_v0.1.0");
    let preview = registry::parse_import(
        &ImportInput { path: None, payload: Some(json.to_string()) },
        &ImportOptions::default(),
    ).unwrap();
    assert_eq!(preview.format, "twofauth_json");
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].account.as_ref().unwrap().secret, TEST_SECRET);
}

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
    assert_eq!(account.service, "Vaultick-Test");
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
    let uri = google_migration_uri();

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
    assert_eq!(account.service, "Vaultick-Test");
    assert_eq!(account.account_name, "test@example.com");
    assert_eq!(account.otp_type, OtpType::Totp);
    assert_eq!(account.algorithm, OtpAlgorithm::Sha1);
    assert_eq!(account.digits, 6);
    assert_eq!(account.period, Some(30));
    assert_eq!(account.secret, TEST_SECRET);
}

#[test]
fn google_migration_without_issuer_infers_google_from_gmail_address() {
    let preview = parse_google_migration_parameter("aayboors@gmail.com", "");
    let account = preview.items[0].account.as_ref().unwrap();

    assert_eq!(account.service, "Google");
    assert_eq!(account.account_name, "aayboors@gmail.com");
}

#[test]
fn google_migration_without_issuer_extracts_service_from_name_prefix() {
    let preview = parse_google_migration_parameter(
        "Github：ywainzh(ywainzh@gmail.com)",
        "",
    );
    let account = preview.items[0].account.as_ref().unwrap();

    assert_eq!(account.service, "GitHub");
    assert_eq!(account.account_name, "ywainzh(ywainzh@gmail.com)");
}

fn parse_google_migration_parameter(
    name: &str,
    issuer: &str,
) -> vaultick_lib::domain::import::ImportPreview {
    registry::parse_import(
        &ImportInput {
            path: None,
            payload: Some(google_migration_uri_for(name, issuer)),
        },
        &ImportOptions::default(),
    )
    .unwrap()
}

fn google_migration_uri() -> String {
    google_migration_uri_for("Vaultick-Test:test@example.com", "Vaultick-Test")
}

fn google_migration_uri_for(name: &str, issuer: &str) -> String {
    let payload = google_auth::Payload {
        otp_parameters: vec![google_auth::payload::OtpParameters {
            secret: decode_secret(TEST_SECRET).unwrap(),
            name: name.to_string(),
            issuer: issuer.to_string(),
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
    format!(
        "otpauth-migration://offline?data={}",
        urlencoding::encode(&data)
    )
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

#[test]
fn empty_payload_falls_back_to_selected_text_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("accounts.json");
    fs::write(&path, include_str!("fixtures/import/freeotp.json")).unwrap();

    let preview = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: Some("   ".to_string()),
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "freeotp");
    assert_eq!(preview.items.len(), 1);
}

#[test]
fn non_empty_payload_takes_precedence_over_selected_file() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("accounts.json");
    fs::write(&path, include_str!("fixtures/import/freeotp.json")).unwrap();

    let preview = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: Some(TEST_URI.to_string()),
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "otpauth");
    assert_eq!(preview.items.len(), 1);
}

#[test]
fn png_qr_file_parses_otpauth_payload() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("account.png");
    write_qr_image(&path, TEST_URI);

    let preview = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "otpauth");
    assert_eq!(preview.items.len(), 1);
}

#[test]
fn image_extension_matching_is_case_insensitive() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("account.JPG");
    write_qr_image(&path, TEST_URI);

    let preview = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "otpauth");
}

#[test]
fn png_qr_file_parses_google_migration_payload() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("google-migration.png");
    write_qr_image(&path, &google_migration_uri());

    let preview = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap();

    assert_eq!(preview.format, "google_migration");
    assert_eq!(preview.items.len(), 1);
}

#[test]
fn image_without_qr_returns_clear_import_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("blank.png");
    image::GrayImage::from_pixel(240, 240, Luma([255])).save(&path).unwrap();

    let error = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap_err();

    assert!(error.to_string().contains("未找到可读取的二维码"));
}

#[test]
fn qr_with_unknown_content_returns_unsupported_format_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("unknown.png");
    write_qr_image(&path, "https://example.com/not-an-otp");

    let error = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap_err();

    assert!(error.to_string().contains("不支持的导入格式"));
}

#[test]
fn corrupt_image_returns_clear_decode_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("corrupt.jpeg");
    fs::write(&path, b"not an image").unwrap();

    let error = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("无法解码图片用于二维码扫描")
    );
}

#[test]
fn missing_file_returns_filesystem_error() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("missing.json");

    let error = registry::parse_import(
        &ImportInput {
            path: Some(path.to_string_lossy().into_owned()),
            payload: None,
        },
        &ImportOptions::default(),
    )
    .unwrap_err();

    assert!(error.to_string().contains("文件系统错误"));
}

fn parse_fixture(payload: &str) -> vaultick_lib::domain::import::ImportPreview {
    registry::parse_import(
        &ImportInput {
            path: None,
            payload: Some(payload.to_string()),
        },
        &ImportOptions::default(),
    )
    .unwrap()
}

fn write_qr_image(path: &std::path::Path, payload: &str) {
    let image = QrCode::new(payload.as_bytes())
        .unwrap()
        .render::<Luma<u8>>()
        .min_dimensions(600, 600)
        .quiet_zone(true)
        .build();
    image.save(path).unwrap();
}

fn test_account_detail() -> AccountDetail {
    AccountDetail {
        id: 1,
        service: "Vaultick-Test".to_string(),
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
