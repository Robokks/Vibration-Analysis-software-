CREATE TABLE IF NOT EXISTS dc_records (
    dc_id           TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES test_runs(run_id),
    gear_label      TEXT NOT NULL,
    direction       TEXT NOT NULL DEFAULT 'FWD',
    parquet_path    TEXT NOT NULL,
    rpm_start       REAL NOT NULL DEFAULT 0.0,
    rpm_end         REAL NOT NULL DEFAULT 0.0,
    sample_rate_hz  REAL NOT NULL DEFAULT 25600.0
);
