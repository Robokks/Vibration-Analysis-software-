CREATE TABLE IF NOT EXISTS test_runs (
    run_id      TEXT PRIMARY KEY,
    model_id    TEXT NOT NULL REFERENCES models(model_id),
    serial_no   TEXT NOT NULL,
    serial_rpt  TEXT,
    test_date   TEXT NOT NULL DEFAULT (datetime('now')),
    operator    TEXT
);
