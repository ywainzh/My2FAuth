//! Group management commands.

use tauri::State;

use crate::db::repositories::groups;
use crate::domain::group::{Group, GroupUpsert};
use crate::error::Result;
use crate::state::AppState;

/// Lists all groups.
#[tauri::command]
pub fn list_groups(state: State<'_, AppState>) -> Result<Vec<Group>> {
    let conn = state.db.lock().expect("db mutex poisoned");
    groups::list_groups(&conn)
}

/// Creates a group.
#[tauri::command]
pub fn create_group(state: State<'_, AppState>, data: GroupUpsert) -> Result<Group> {
    let conn = state.db.lock().expect("db mutex poisoned");
    groups::create_group(&conn, &data)
}

/// Updates a group.
#[tauri::command]
pub fn update_group(state: State<'_, AppState>, id: i64, data: GroupUpsert) -> Result<Group> {
    let conn = state.db.lock().expect("db mutex poisoned");
    groups::update_group(&conn, id, &data)
}

/// Deletes a group.
#[tauri::command]
pub fn delete_group(state: State<'_, AppState>, id: i64) -> Result<()> {
    let conn = state.db.lock().expect("db mutex poisoned");
    groups::delete_group(&conn, id)
}

/// Saves group order.
#[tauri::command]
pub fn reorder_groups(state: State<'_, AppState>, ordered_ids: Vec<i64>) -> Result<()> {
    let mut conn = state.db.lock().expect("db mutex poisoned");
    groups::reorder_groups(&mut conn, &ordered_ids)
}
