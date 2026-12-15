CREATE TABLE IF NOT EXISTS summaries (
    summary_id      TEXT PRIMARY KEY,
    model_id        TEXT NOT NULL REFERENCES models(model_id),
    parameter_name  TEXT NOT NULL,
    mean_value      REAL NOT NULL,
    std_value       REAL NOT NULL,
    n               INTEGER NOT NULL DEFAULT 0,
    updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
);
