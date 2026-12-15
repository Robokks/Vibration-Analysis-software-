use axum::{extract::{Query, State}, routing::get, Json, Router, http::StatusCode};
use serde::{Deserialize, Serialize};
use crate::types::DbPool;

#[derive(Deserialize)]
pub struct SummaryParams {
    pub model_id: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SummaryRow {
    pub summary_id: String,
    pub model_id: String,
    pub parameter_name: String,
    pub mean_value: f64,
    pub std_value: f64,
    pub n: i64,
    pub updated_at: String,
}

async fn list_summaries(
    State(pool): State<DbPool>,
    Query(params): Query<SummaryParams>,
) -> Result<Json<Vec<SummaryRow>>, StatusCode> {
    let rows = if let Some(mid) = params.model_id {
        sqlx::query_as::<_, SummaryRow>(
            "SELECT summary_id, model_id, parameter_name, mean_value, std_value, n, updated_at \
             FROM summaries WHERE model_id = ? ORDER BY summary_id DESC",
        )
        .bind(mid)
        .fetch_all(&pool)
        .await
    } else {
        sqlx::query_as::<_, SummaryRow>(
            "SELECT summary_id, model_id, parameter_name, mean_value, std_value, n, updated_at \
             FROM summaries ORDER BY summary_id DESC",
        )
        .fetch_all(&pool)
        .await
    }
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows))
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/", get(list_summaries))
        .with_state(pool)
}
