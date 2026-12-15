use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlcState {
    pub state: String,
    pub nvh_cmd: Option<String>,
    pub serial_number: Option<String>,
    pub model_id: Option<String>,
}

pub type DbPool = sqlx::SqlitePool;

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub detail: String,
}

impl ApiError {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { detail: msg.into() }
    }
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
        (status, axum::Json(self)).into_response()
    }
}

pub fn not_found(msg: impl Into<String>) -> (axum::http::StatusCode, axum::Json<ApiError>) {
    (axum::http::StatusCode::NOT_FOUND, axum::Json(ApiError::new(msg)))
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TestRun {
    pub test_run_id: String,
    pub model_id: String,
    pub serial_number: String,
    pub operator_id: Option<String>,
    pub shift_number: Option<String>,
    pub repeat_number: i64,
    pub line_id: Option<String>,
    pub station_id: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub overall_result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct DcRecord {
    pub dc_id: String,
    pub test_run_id: String,
    pub gear_label: String,
    pub direction: String,
    pub rpm_start: f64,
    pub rpm_end: f64,
    pub sample_rate_hz: f64,
    pub parquet_path: String,
    pub result: String,
    pub fail_reason_codes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Model {
    pub model_id: String,
    pub model_name: String,
    pub drive_teeth_json: String,
    pub idler_teeth_1_json: String,
    pub idler_teeth_2_json: String,
    pub layshaft_teeth_json: String,
    pub drive_shaft_bearing_roll_json: String,
    pub layshaft_bearing_roll_json: String,
    pub fdr_teeth_json: String,
    pub fd_sel_json: String,
    pub ratios_json: String,
}
