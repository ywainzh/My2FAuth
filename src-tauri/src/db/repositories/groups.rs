//! Group repository for group CRUD and ordering.

use rusqlite::{params, Connection};

use crate::desktop::paths::now_string;
use crate::domain::group::{Group, GroupUpsert};
use crate::error::{AppError, Result};

/// Lists groups in manual order.
pub fn list_groups(conn: &Connection) -> Result<Vec<Group>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, color, order_index, show_in_chips, created_at, updated_at
         FROM groups ORDER BY order_index ASC, id ASC",
    )?;
    let rows = stmt.query_map([], map_group)?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(Into::into)
}

/// Creates a new group.
pub fn create_group(conn: &Connection, input: &GroupUpsert) -> Result<Group> {
    validate_group(input)?;
    let now = now_string();
    let order_index: i64 = conn.query_row(
        "SELECT COALESCE(MAX(order_index), -1) + 1 FROM groups",
        [],
        |row| row.get(0),
    )?;
    conn.execute(
        "INSERT INTO groups(name, color, order_index, show_in_chips, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.name.trim(),
            input.color.trim(),
            order_index,
            input.show_in_chips,
            now,
            now
        ],
    )?;
    get_group(conn, conn.last_insert_rowid())
}

/// Updates an existing group.
pub fn update_group(conn: &Connection, id: i64, input: &GroupUpsert) -> Result<Group> {
    validate_group(input)?;
    conn.execute(
        "UPDATE groups SET name = ?1, color = ?2, show_in_chips = ?3, updated_at = ?4 WHERE id = ?5",
        params![
            input.name.trim(),
            input.color.trim(),
            input.show_in_chips,
            now_string(),
            id
        ],
    )?;
    get_group(conn, id)
}

/// Deletes a group.
pub fn delete_group(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM groups WHERE id = ?1", params![id])?;
    Ok(())
}

/// Saves group order.
pub fn reorder_groups(conn: &mut Connection, ordered_ids: &[i64]) -> Result<()> {
    let tx = conn.transaction()?;
    for (index, id) in ordered_ids.iter().enumerate() {
        tx.execute(
            "UPDATE groups SET order_index = ?1, updated_at = ?2 WHERE id = ?3",
            params![index as i64, now_string(), id],
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn get_group(conn: &Connection, id: i64) -> Result<Group> {
    conn.query_row(
        "SELECT id, name, color, order_index, show_in_chips, created_at, updated_at FROM groups WHERE id = ?1",
        params![id],
        map_group,
    )
    .map_err(Into::into)
}

fn map_group(row: &rusqlite::Row<'_>) -> rusqlite::Result<Group> {
    Ok(Group {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        order_index: row.get(3)?,
        show_in_chips: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

fn validate_group(input: &GroupUpsert) -> Result<()> {
    if input.name.trim().is_empty() {
        return Err(AppError::Validation("group name is required".to_string()));
    }
    if !input.color.starts_with('#') || input.color.len() != 7 {
        return Err(AppError::Validation("group color must be #RRGGBB".to_string()));
    }
    Ok(())
}
