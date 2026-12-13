//! Icon repository for local, imported, fetched, and remote-synced icon assets.

use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::desktop::paths::now_string;
use crate::error::{AppError, Result};

/// Icon metadata and data URL returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IconItem {
    /// Database icon id.
    pub id: i64,
    /// Display name of the icon.
    pub name: String,
    /// MIME type of the stored image.
    pub mime: String,
    /// Origin of the icon (`custom`, `favicon`, `remote`, `import`).
    pub source: String,
    /// Service name aliases used for automatic matching.
    pub aliases: Vec<String>,
    /// Optional foreground accent color.
    pub color: Option<String>,
    /// Optional background color.
    pub background: Option<String>,
    /// Optional remote registry identifier.
    pub remote_id: Option<String>,
    /// Base64 data URL ready for `<img src>`.
    pub data_url: String,
    /// Creation timestamp.
    pub created_at: String,
    /// Last update timestamp.
    pub updated_at: Option<String>,
}

/// Input payload for creating or updating icon metadata.
#[derive(Debug, Clone)]
pub struct IconMetaInput {
    /// Display name.
    pub name: String,
    /// Matching aliases.
    pub aliases: Vec<String>,
    /// Optional accent color.
    pub color: Option<String>,
    /// Optional background color.
    pub background: Option<String>,
    /// Optional remote registry identifier.
    pub remote_id: Option<String>,
}

/// Stores an icon blob and returns its id, de-duplicated by content hash.
pub fn store_icon(
    conn: &Connection,
    name: &str,
    mime: &str,
    source: &str,
    content: &[u8],
) -> Result<i64> {
    let item = upsert_icon_blob(
        conn,
        IconMetaInput {
            name: name.to_string(),
            aliases: Vec::new(),
            color: None,
            background: None,
            remote_id: None,
        },
        mime,
        source,
        content,
    )?;
    Ok(item.id)
}

/// Stores or updates an icon blob with metadata, de-duplicated by content hash or remote id.
pub fn upsert_icon_blob(
    conn: &Connection,
    meta: IconMetaInput,
    mime: &str,
    source: &str,
    content: &[u8],
) -> Result<IconItem> {
    let sha256 = hex::encode(Sha256::digest(content));
    let now = now_string();
    let normalized_aliases = normalize_aliases(&meta.aliases);
    let aliases_json = serde_json::to_string(&normalized_aliases)?;
    let name = meta.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("图标名称不能为空".to_string()));
    }

    if let Some(remote_id) = meta.remote_id.as_deref() {
        let existing_by_remote: Option<i64> = conn
            .query_row(
                "SELECT id FROM icons WHERE remote_id = ?1",
                params![remote_id],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing_by_remote {
            let duplicate_sha: Option<i64> = conn
                .query_row(
                    "SELECT id FROM icons WHERE sha256 = ?1 AND id != ?2",
                    params![sha256, id],
                    |row| row.get(0),
                )
                .optional()?;
            if duplicate_sha.is_none() {
                conn.execute(
                    "UPDATE icons
                     SET name = ?1, mime = ?2, source = ?3, content = ?4, sha256 = ?5,
                         aliases_json = ?6, color = ?7, background = ?8, updated_at = ?9
                     WHERE id = ?10",
                    params![
                        name,
                        mime,
                        source,
                        content,
                        sha256,
                        aliases_json,
                        meta.color,
                        meta.background,
                        now,
                        id
                    ],
                )?;
                return get_icon(conn, id);
            }
        }
    }

    let existing_by_sha: Option<i64> = conn
        .query_row(
            "SELECT id FROM icons WHERE sha256 = ?1",
            params![sha256],
            |row| row.get(0),
        )
        .optional()?;

    let id = if let Some(id) = existing_by_sha {
        conn.execute(
            "UPDATE icons
             SET name = ?1,
                 aliases_json = CASE WHEN ?2 != '[]' THEN ?2 ELSE aliases_json END,
                 color = COALESCE(?3, color),
                 background = COALESCE(?4, background),
                 remote_id = COALESCE(?5, remote_id),
                 updated_at = ?6
             WHERE id = ?7",
            params![
                name,
                aliases_json,
                meta.color,
                meta.background,
                meta.remote_id,
                now,
                id
            ],
        )?;
        id
    } else {
        conn.execute(
            "INSERT INTO icons(
                name, mime, source, content, sha256,
                aliases_json, color, background, remote_id, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                name,
                mime,
                source,
                content,
                sha256,
                aliases_json,
                meta.color,
                meta.background,
                meta.remote_id,
                now,
                now
            ],
        )?;
        conn.last_insert_rowid()
    };

    get_icon(conn, id)
}

/// Lists all stored icons ordered by most recently updated/created first.
pub fn list_icons(conn: &Connection) -> Result<Vec<IconItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, mime, source, content, aliases_json, color, background, remote_id, created_at, updated_at
         FROM icons
         ORDER BY COALESCE(updated_at, created_at) DESC, id DESC",
    )?;
    let rows = stmt.query_map([], map_icon_row)?;
    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

/// Fetches a single icon by id.
pub fn get_icon(conn: &Connection, id: i64) -> Result<IconItem> {
    conn.query_row(
        "SELECT id, name, mime, source, content, aliases_json, color, background, remote_id, created_at, updated_at
         FROM icons WHERE id = ?1",
        params![id],
        map_icon_row,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("图标 {id} 不存在")))
}

/// Updates an icon's display name, aliases, and optional colors.
pub fn update_icon_meta(
    conn: &Connection,
    id: i64,
    name: &str,
    aliases: &[String],
    color: Option<String>,
    background: Option<String>,
) -> Result<IconItem> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("图标名称不能为空".to_string()));
    }
    let aliases_json = serde_json::to_string(&normalize_aliases(aliases))?;
    let updated = conn.execute(
        "UPDATE icons
         SET name = ?1, aliases_json = ?2, color = ?3, background = ?4, updated_at = ?5
         WHERE id = ?6",
        params![trimmed, aliases_json, color, background, now_string(), id],
    )?;
    if updated == 0 {
        return Err(AppError::NotFound(format!("图标 {id} 不存在")));
    }
    get_icon(conn, id)
}

/// Deletes an icon by id. Accounts referencing it will have `icon_id` set to NULL.
pub fn delete_icon(conn: &Connection, id: i64) -> Result<()> {
    let deleted = conn.execute("DELETE FROM icons WHERE id = ?1", params![id])?;
    if deleted == 0 {
        return Err(AppError::NotFound(format!("图标 {id} 不存在")));
    }
    Ok(())
}

/// Finds an existing remote icon's sha256 by its `remote_id`.
pub fn find_remote_icon_sha256(conn: &Connection, remote_id: &str) -> Result<Option<String>> {
    conn.query_row(
        "SELECT sha256 FROM icons WHERE remote_id = ?1",
        params![remote_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(Into::into)
}

fn normalize_aliases(aliases: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for alias in aliases {
        let trimmed = alias.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !result
            .iter()
            .any(|existing: &String| existing.eq_ignore_ascii_case(trimmed))
        {
            result.push(trimmed.to_string());
        }
    }
    result
}

fn map_icon_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<IconItem> {
    let mime: String = row.get(2)?;
    let content: Vec<u8> = row.get(4)?;
    let aliases_json: String = row.get(5)?;
    let aliases: Vec<String> = serde_json::from_str(&aliases_json).unwrap_or_default();
    let encoded = base64::engine::general_purpose::STANDARD.encode(&content);
    Ok(IconItem {
        id: row.get(0)?,
        name: row.get(1)?,
        mime: mime.clone(),
        source: row.get(3)?,
        aliases,
        color: row.get(6)?,
        background: row.get(7)?,
        remote_id: row.get(8)?,
        data_url: format!("data:{mime};base64,{encoded}"),
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
    })
}
