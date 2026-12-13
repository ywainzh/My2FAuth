//! Lightweight SQL migration runner for the local SQLite database.

use rusqlite::{params, Connection};

use crate::desktop::paths::now_string;
use crate::error::Result;

const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../../migrations/001_init.sql")),
    ("002_indexes", include_str!("../../migrations/002_indexes.sql")),
    (
        "003_icons_metadata",
        include_str!("../../migrations/003_icons_metadata.sql"),
    ),
];

/// Runs all pending database migrations.
pub fn run_migrations(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version TEXT PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    for (version, sql) in MIGRATIONS {
        let applied: i64 = conn.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE version = ?1",
            params![version],
            |row| row.get(0),
        )?;
        if applied == 0 {
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT INTO schema_migrations(version, applied_at) VALUES (?1, ?2)",
                params![version, now_string()],
            )?;
        }
    }
    Ok(())
}
