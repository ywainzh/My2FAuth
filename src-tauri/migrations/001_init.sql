PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
  version TEXT PRIMARY KEY,
  applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS profile (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  display_name TEXT NOT NULL,
  password_hash TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS crypto_keys (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kdf_algorithm TEXT NOT NULL,
  kdf_params_json TEXT NOT NULL,
  salt BLOB NOT NULL,
  dek_cipher BLOB NOT NULL,
  dek_nonce BLOB NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS icons (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  mime TEXT NOT NULL,
  source TEXT NOT NULL,
  content BLOB NOT NULL,
  sha256 TEXT NOT NULL UNIQUE,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  otp_type TEXT NOT NULL CHECK (otp_type IN ('totp', 'hotp', 'steam')),
  service TEXT NOT NULL,
  account_name TEXT NOT NULL,
  algorithm TEXT NOT NULL DEFAULT 'sha1' CHECK (algorithm IN ('sha1', 'sha256', 'sha512', 'md5')),
  digits INTEGER NOT NULL DEFAULT 6,
  period INTEGER,
  counter INTEGER,
  secret_plain TEXT,
  secret_cipher BLOB,
  secret_nonce BLOB,
  legacy_uri_plain TEXT,
  legacy_uri_cipher BLOB,
  legacy_uri_nonce BLOB,
  icon_id INTEGER REFERENCES icons(id) ON DELETE SET NULL,
  order_index INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  CHECK (
    (secret_plain IS NOT NULL AND secret_cipher IS NULL AND secret_nonce IS NULL)
    OR
    (secret_plain IS NULL AND secret_cipher IS NOT NULL AND secret_nonce IS NOT NULL)
  )
);

CREATE TABLE IF NOT EXISTS groups (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  color TEXT NOT NULL DEFAULT '#3B82F6',
  order_index INTEGER NOT NULL DEFAULT 0,
  show_in_chips INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS account_group_assignments (
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  group_id INTEGER NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
  created_at TEXT NOT NULL,
  PRIMARY KEY (account_id, group_id)
);

CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS backups (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  path TEXT NOT NULL,
  sha256 TEXT NOT NULL,
  reason TEXT NOT NULL,
  created_at TEXT NOT NULL
);
