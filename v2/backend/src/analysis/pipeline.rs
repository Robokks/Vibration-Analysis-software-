use anyhow::Result;
use serde_json::Value;

/// Stub: load parquet signal, run windowed-stats + order analysis, return JSON.
pub fn compute_consolidated(
    parquet_path: &str,
    _rpm_start: f64,
    _rpm_end: f64,
    _sample_rate_hz: f64,
) -> Result<Value> {
    // TODO: load parquet, run windowed_stats + order_spectrum, aggregate
    let _ = parquet_path;
    Ok(serde_json::json!({"status": "stub"}))
}

pub fn compute_detailed(
    parquet_path: &str,
    _rpm_start: f64,
    _rpm_end: f64,
    _sample_rate_hz: f64,
) -> Result<Vec<Value>> {
    let _ = parquet_path;
    Ok(vec![])
}

pub fn compute_code_result(
    parquet_path: &str,
    _rpm_start: f64,
    _rpm_end: f64,
    _sample_rate_hz: f64,
) -> Result<Vec<Value>> {
    let _ = parquet_path;
    Ok(vec![])
}
