use std::io::Cursor;

use base64::{engine::general_purpose::STANDARD, Engine};
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use vaultick_lib::db::migrations::run_migrations;
use vaultick_lib::db::repositories::icons;
use vaultick_lib::icons::store::store_uploaded_icon;
use rusqlite::{params, Connection};

#[test]
fn icon_metadata_migration_preserves_legacy_content_and_account_binding() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(include_str!("../migrations/001_init.sql"))
        .unwrap();
    conn.execute_batch(include_str!("../migrations/002_indexes.sql"))
        .unwrap();
    for version in ["001_init", "002_indexes"] {
        conn.execute(
            "INSERT INTO schema_migrations(version, applied_at) VALUES (?1, '2026-12-01T00:00:00Z')",
            [version],
        )
        .unwrap();
    }
    let content = b"legacy icon bytes";
    conn.execute(
        "INSERT INTO icons(id, name, mime, source, content, sha256, created_at)
         VALUES (1, 'Legacy', 'image/png', 'import', ?1, 'legacy-hash', '2026-12-01T00:00:00Z')",
        params![content.as_slice()],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO accounts(otp_type, service, account_name, secret_plain, icon_id, created_at, updated_at)
         VALUES ('totp', 'Legacy', 'demo', 'JBSWY3DPEHPK3PXP', 1, '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z');",
    )
    .unwrap();

    run_migrations(&conn).unwrap();
    run_migrations(&conn).unwrap();

    let item = icons::get_icon(&conn, 1).unwrap();
    assert_eq!(item.name, "Legacy");
    assert_eq!(item.source, "import");
    assert!(item.aliases.is_empty());
    assert_eq!(item.data_url, format!("data:image/png;base64,{}", STANDARD.encode(content)));
    let binding: i64 = conn
        .query_row("SELECT icon_id FROM accounts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(binding, 1);
    let migration_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0))
        .unwrap();
    assert_eq!(migration_count, 3);

    icons::delete_icon(&conn, 1).unwrap();
    let binding: Option<i64> = conn
        .query_row("SELECT icon_id FROM accounts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(binding, None);
    let secret: String = conn
        .query_row("SELECT secret_plain FROM accounts", [], |row| row.get(0))
        .unwrap();
    assert_eq!(secret, "JBSWY3DPEHPK3PXP");
}

#[test]
fn uploaded_icons_resize_deduplicate_and_persist_edited_metadata() {
    let conn = Connection::open_in_memory().unwrap();
    run_migrations(&conn).unwrap();
    let image = RgbaImage::from_pixel(512, 256, Rgba([30, 60, 90, 255]));
    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut buffer, ImageFormat::Png)
        .unwrap();
    let data_url = format!("data:image/png;base64,{}", STANDARD.encode(buffer.into_inner()));
    let upload = || {
        store_uploaded_icon(
            &conn,
            "Example",
            "image/png",
            &data_url,
            vec![" example.com ".to_string(), "EXAMPLE.COM".to_string()],
            Some("#123456".to_string()),
            None,
        )
        .unwrap()
    };
    let first = upload();
    let second = upload();
    assert_eq!(first.id, second.id);
    assert_eq!(icons::list_icons(&conn).unwrap().len(), 1);
    assert_eq!(second.aliases, ["example.com"]);
    let bytes = STANDARD.decode(second.data_url.split_once(',').unwrap().1).unwrap();
    let normalized = image::load_from_memory(&bytes).unwrap();
    assert_eq!((normalized.width(), normalized.height()), (128, 64));

    icons::update_icon_meta(
        &conn,
        first.id,
        "Updated",
        &["updated.example".to_string()],
        Some("#abcdef".to_string()),
        Some("#ffffff".to_string()),
    )
    .unwrap();
    let edited = icons::get_icon(&conn, first.id).unwrap();
    assert_eq!(edited.name, "Updated");
    assert_eq!(edited.aliases, ["updated.example"]);
    assert_eq!(edited.color.as_deref(), Some("#abcdef"));
    assert_eq!(edited.background.as_deref(), Some("#ffffff"));
}
