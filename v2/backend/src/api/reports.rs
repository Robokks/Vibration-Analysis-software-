use axum::{extract::{Query, State}, routing::get, Json, Router, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::types::DbPool;

#[derive(Deserialize)]
pub struct ReportParams {
    pub dc_id: String,
}

#[derive(Serialize)]
pub struct ConsolidatedReport {
    pub dc_id: String,
    pub gear_label: String,
    pub direction: String,
    pub stats: serde_json::Value,
}

#[derive(Serialize)]
pub struct DetailedReport {
    pub dc_id: String,
    pub rows: Vec<serde_json::Value>,
}

#[derive(Serialize)]
pub struct CodeResultReport {
    pub dc_id: String,
    pub rows: Vec<serde_json::Value>,
}

async fn get_consolidated(
    State(pool): State<DbPool>,
    Query(params): Query<ReportParams>,
) -> Result<Json<ConsolidatedReport>, StatusCode> {
    let row = sqlx::query(
        "SELECT dc_id, gear_label, direction, parquet_path, rpm_start, rpm_end, sample_rate_hz \
         FROM dc_records WHERE dc_id = ?",
    )
    .bind(&params.dc_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let dc_id: String = row.get("dc_id");
    let gear_label: String = row.get("gear_label");
    let direction: String = row.get("direction");
    let parquet_path: String = row.get("parquet_path");
    let rpm_start: f64 = row.get("rpm_start");
    let rpm_end: f64 = row.get("rpm_end");
    let sample_rate_hz: f64 = row.get("sample_rate_hz");

    let stats = crate::analysis::pipeline::compute_consolidated(
        &parquet_path, rpm_start, rpm_end, sample_rate_hz,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(ConsolidatedReport { dc_id, gear_label, direction, stats }))
}

async fn get_detailed(
    State(pool): State<DbPool>,
    Query(params): Query<ReportParams>,
) -> Result<Json<DetailedReport>, StatusCode> {
    let row = sqlx::query(
        "SELECT dc_id, parquet_path, rpm_start, rpm_end, sample_rate_hz \
         FROM dc_records WHERE dc_id = ?",
    )
    .bind(&params.dc_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let dc_id: String = row.get("dc_id");
    let parquet_path: String = row.get("parquet_path");
    let rpm_start: f64 = row.get("rpm_start");
    let rpm_end: f64 = row.get("rpm_end");
    let sample_rate_hz: f64 = row.get("sample_rate_hz");

    let rows = crate::analysis::pipeline::compute_detailed(
        &parquet_path, rpm_start, rpm_end, sample_rate_hz,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(DetailedReport { dc_id, rows }))
}

async fn get_code_result(
    State(pool): State<DbPool>,
    Query(params): Query<ReportParams>,
) -> Result<Json<CodeResultReport>, StatusCode> {
    let row = sqlx::query(
        "SELECT dc_id, parquet_path, rpm_start, rpm_end, sample_rate_hz \
         FROM dc_records WHERE dc_id = ?",
    )
    .bind(&params.dc_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    let dc_id: String = row.get("dc_id");
    let parquet_path: String = row.get("parquet_path");
    let rpm_start: f64 = row.get("rpm_start");
    let rpm_end: f64 = row.get("rpm_end");
    let sample_rate_hz: f64 = row.get("sample_rate_hz");

    let rows = crate::analysis::pipeline::compute_code_result(
        &parquet_path, rpm_start, rpm_end, sample_rate_hz,
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(CodeResultReport { dc_id, rows }))
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/consolidated", get(get_consolidated))
        .route("/detailed", get(get_detailed))
        .route("/code-result", get(get_code_result))
        .with_state(pool)
}
