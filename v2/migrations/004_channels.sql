CREATE TABLE IF NOT EXISTS channels (
    channel_id      TEXT PRIMARY KEY,
    model_id        TEXT NOT NULL REFERENCES models(model_id),
    channel_no      INTEGER NOT NULL,
    label           TEXT NOT NULL,
    sensitivity     REAL NOT NULL DEFAULT 1.0,
    unit            TEXT NOT NULL DEFAULT 'g'
);
