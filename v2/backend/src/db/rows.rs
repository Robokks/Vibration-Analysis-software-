use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct ModelRow {
    pub model_id: String,
    pub name: String,
    pub customer: Option<String>,
    pub teeth_json: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct TestRunRow {
    pub run_id: String,
    pub model_id: String,
    pub serial_no: String,
    pub serial_rpt: Option<String>,
    pub test_date: String,
    pub operator: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct DcRecordRow {
    pub dc_id: String,
    pub run_id: String,
    pub gear_label: String,
    pub direction: String,
    pub parquet_path: String,
    pub rpm_start: f64,
    pub rpm_end: f64,
    pub sample_rate_hz: f64,
}
