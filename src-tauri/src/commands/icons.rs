//! Icon management commands for local upload, favicon fetching, and remote sync.

use tauri::State;

use crate::db::repositories::icons::{self, IconItem};
use crate::error::Result;
use crate::icons::store::{
    fetch_and_store_favicon, store_uploaded_icon, sync_remote_icons as run_remote_sync,
    RemoteIconSyncResult, DEFAULT_REMOTE_ICON_MANIFEST_URL,
};
use crate::state::AppState;

/// Lists all stored custom, fetched, imported, and remote-synced icons.
#[tauri::command]
pub fn list_icons(state: State<'_, AppState>) -> Result<Vec<IconItem>> {
    let conn = state.db.lock().expect("db mutex poisoned");
    icons::list_icons(&conn)
}

/// Uploads or pastes a local image (PNG/JPEG/WebP/SVG/ICO) into SQLite.
#[tauri::command]
pub fn upload_icon(
    state: State<'_, AppState>,
    name: String,
    mime: String,
    base64_data: String,
    aliases: Option<Vec<String>>,
    color: Option<String>,
    background: Option<String>,
) -> Result<IconItem> {
    let conn = state.db.lock().expect("db mutex poisoned");
    store_uploaded_icon(
        &conn,
        &name,
        &mime,
        &base64_data,
        aliases.unwrap_or_default(),
        color,
        background,
    )
}

/// Updates an existing icon's name, aliases, and optional colors.
#[tauri::command]
pub fn update_icon(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    aliases: Vec<String>,
    color: Option<String>,
    background: Option<String>,
) -> Result<IconItem> {
    let conn = state.db.lock().expect("db mutex poisoned");
    icons::update_icon_meta(&conn, id, &name, &aliases, color, background)
}

/// Deletes an icon from SQLite.
#[tauri::command]
pub fn delete_icon(state: State<'_, AppState>, id: i64) -> Result<()> {
    let conn = state.db.lock().expect("db mutex poisoned");
    icons::delete_icon(&conn, id)
}

/// Fetches a website favicon by domain or URL and stores it in SQLite.
#[tauri::command]
pub fn fetch_favicon(
    state: State<'_, AppState>,
    domain: String,
    name: Option<String>,
    aliases: Option<Vec<String>>,
) -> Result<IconItem> {
    let conn = state.db.lock().expect("db mutex poisoned");
    fetch_and_store_favicon(&conn, &domain, name, aliases.unwrap_or_default())
}

/// Syncs icons incrementally from a remote GitHub/HTTP manifest JSON.
#[tauri::command]
pub fn sync_remote_icons(
    state: State<'_, AppState>,
    manifest_url: Option<String>,
) -> Result<RemoteIconSyncResult> {
    let conn = state.db.lock().expect("db mutex poisoned");
    run_remote_sync(&conn, manifest_url)
}

/// Returns the default remote icon registry manifest URL.
#[tauri::command]
pub fn get_default_icon_manifest_url() -> String {
    DEFAULT_REMOTE_ICON_MANIFEST_URL.to_string()
}
