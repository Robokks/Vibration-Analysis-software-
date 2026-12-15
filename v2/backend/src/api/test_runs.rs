use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use crate::types::{DbPool, DcRecord, TestRun, not_found};

#[derive(Deserialize)]
pub struct ListParams {
    model_id: Option<String>,
}

#[derive(Serialize)]
pub struct TestRunDetail {
    pub test_run: TestRun,
    pub dc_records: Vec<DcRecord>,
}

const TR_COLS: &str = "test_run_id, model_id, serial_number, operator_id, shift_number, \
    repeat_number, line_id, station_id, started_at, finished_at, overall_result";

const DC_COLS: &str = "dc_id, test_run_id, gear_label, direction, rpm_start, rpm_end, \
    sample_rate_hz, parquet_path, result, fail_reason_codes";

async fn list_test_runs(
    State(pool): State<DbPool>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<TestRun>>, StatusCode> {
    let rows = if let Some(mid) = params.model_id {
        sqlx::query_as::<_, TestRun>(
            &format!("SELECT {TR_COLS} FROM test_runs WHERE model_id = ? ORDER BY started_at DESC"),
        )
        .bind(mid)
        .fetch_all(&pool)
        .await
    } else {
        sqlx::query_as::<_, TestRun>(
            &format!("SELECT {TR_COLS} FROM test_runs ORDER BY started_at DESC"),
        )
        .fetch_all(&pool)
        .await
    }
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows))
}

async fn get_test_run(
    State(pool): State<DbPool>,
    Path(test_run_id): Path<String>,
) -> Result<Json<TestRunDetail>, (StatusCode, Json<crate::types::ApiError>)> {
    let run = sqlx::query_as::<_, TestRun>(
        &format!("SELECT {TR_COLS} FROM test_runs WHERE test_run_id = ?"),
    )
    .bind(&test_run_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| not_found("db error"))?
    .ok_or_else(|| not_found(format!("no test_run {test_run_id:?}")))?;

    let dc_records = sqlx::query_as::<_, DcRecord>(
        &format!("SELECT {DC_COLS} FROM dc_records WHERE test_run_id = ?"),
    )
    .bind(&test_run_id)
    .fetch_all(&pool)
    .await
    .map_err(|_| not_found("db error"))?;

    Ok(Json(TestRunDetail { test_run: run, dc_records }))
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/", get(list_test_runs))
        .route("/:test_run_id", get(get_test_run))
        .with_state(pool)
}
