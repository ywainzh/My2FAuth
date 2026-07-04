//! Icon storage wrapper.

use base64::Engine;
use rusqlite::Connection;

use crate::db::repositories::icons;
use crate::error::Result;

/// Stores a Base64 icon payload imported from another authenticator.
pub fn store_imported_icon(
    conn: &Connection,
    name: &str,
    mime: &str,
    base64_content: &str,
) -> Result<i64> {
    let content = base64::engine::general_purpose::STANDARD.decode(base64_content)?;
    icons::store_icon(conn, name, mime, "import", &content)
}
