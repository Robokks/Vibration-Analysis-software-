CREATE TABLE IF NOT EXISTS models (
    model_id    TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    customer    TEXT,
    teeth_json  TEXT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);
