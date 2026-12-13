ALTER TABLE icons ADD COLUMN aliases_json TEXT NOT NULL DEFAULT '[]';
ALTER TABLE icons ADD COLUMN color TEXT;
ALTER TABLE icons ADD COLUMN background TEXT;
ALTER TABLE icons ADD COLUMN remote_id TEXT;
ALTER TABLE icons ADD COLUMN updated_at TEXT;

CREATE INDEX IF NOT EXISTS idx_icons_remote_id ON icons(remote_id);
CREATE INDEX IF NOT EXISTS idx_icons_source ON icons(source);
