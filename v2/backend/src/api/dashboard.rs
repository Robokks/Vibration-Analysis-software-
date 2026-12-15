use axum::{extract::State, routing::get, Json, Router, http::StatusCode};
use serde::Serialize;
use sqlx::Row;
use crate::types::{DbPool, TestRun};

#[derive(Serialize)]
pub struct DashboardSummary {
    pub total_runs: i64,
    pub pass_count: i64,
    pub fail_count: i64,
    pub recent_runs: Vec<TestRun>,
}

async fn get_dashboard(State(pool): State<DbPool>) -> Result<Json<DashboardSummary>, StatusCode> {
    let row = sqlx::query(
        r#"SELECT
           COUNT(*) as total,
           SUM(CASE WHEN overall_result = 'PASS' THEN 1 ELSE 0 END) as pass_count,
           SUM(CASE WHEN overall_result = 'FAIL' THEN 1 ELSE 0 END) as fail_count
           FROM test_runs"#,
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total: i64 = row.try_get("total").unwrap_or(0);
    let pass_count: i64 = row.try_get("pass_count").unwrap_or(0);
    let fail_count: i64 = row.try_get("fail_count").unwrap_or(0);

    let recent = sqlx::query_as::<_, TestRun>(
        r#"SELECT test_run_id, model_id, serial_number, operator_id, shift_number,
           repeat_number, line_id, station_id, started_at, finished_at, overall_result
           FROM test_runs ORDER BY started_at DESC LIMIT 10"#,
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(DashboardSummary { total_runs: total, pass_count, fail_count, recent_runs: recent }))
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/", get(get_dashboard))
        .with_state(pool)
}
