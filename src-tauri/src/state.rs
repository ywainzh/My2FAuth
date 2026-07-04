//! Shared application state managed by Tauri and backend services.

use std::sync::Mutex;

use rusqlite::Connection;
use zeroize::Zeroizing;

/// Runtime application state shared by Tauri commands.
pub struct AppState {
    /// SQLite connection guarded for command-level access.
    pub db: Mutex<Connection>,
    /// In-memory data encryption key available after unlock.
    pub dek: Mutex<Option<Zeroizing<Vec<u8>>>>,
}

impl AppState {
    /// Creates a new shared application state from an opened SQLite connection.
    pub fn new(db: Connection) -> Self {
        Self {
            db: Mutex::new(db),
            dek: Mutex::new(None),
        }
    }

    /// Stores the active data encryption key in memory.
    pub fn set_dek(&self, dek: Vec<u8>) {
        *self.dek.lock().expect("dek mutex poisoned") = Some(Zeroizing::new(dek));
    }

    /// Clears the active data encryption key from memory.
    pub fn clear_dek(&self) {
        *self.dek.lock().expect("dek mutex poisoned") = None;
    }

    /// Returns a clone of the active data encryption key if the app is unlocked.
    pub fn dek(&self) -> Option<Zeroizing<Vec<u8>>> {
        self.dek.lock().expect("dek mutex poisoned").as_ref().map(|key| {
            let mut copy = Vec::with_capacity(key.len());
            copy.extend_from_slice(key.as_slice());
            Zeroizing::new(copy)
        })
    }
}
