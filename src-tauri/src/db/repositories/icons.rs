//! Icon repository for imported local image assets.

use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

use crate::desktop::paths::now_string;
use crate::error::Result;

/// Stores an icon blob and returns its id, de-duplicated by content hash.
pub fn store_icon(conn: &Connection, name: &str, mime: &str, source: &str, content: &[u8]) -> Result<i64> {
    let sha256 = hex::encode(Sha256::digest(content));
    conn.execute(
        "INSERT OR IGNORE INTO icons(name, mime, source, content, sha256, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, mime, source, content, sha256, now_string()],
    )?;
    conn.query_row(
        "SELECT id FROM icons WHERE sha256 = ?1",
        params![sha256],
        |row| row.get(0),
    )
    .map_err(Into::into)
}
