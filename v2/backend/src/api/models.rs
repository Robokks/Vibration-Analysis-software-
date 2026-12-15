use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use crate::types::{DbPool, Model, not_found};

#[derive(Deserialize)]
pub struct ModelCreate {
    pub model_id: String,
    pub model_name: String,
    pub drive_teeth_json: String,
    pub idler_teeth_1_json: String,
    pub idler_teeth_2_json: Option<String>,
    pub layshaft_teeth_json: String,
    pub drive_shaft_bearing_roll_json: Option<String>,
    pub layshaft_bearing_roll_json: Option<String>,
    pub fdr_teeth_json: Option<String>,
    pub fd_sel_json: Option<String>,
    pub ratios_json: String,
}

const MODEL_COLS: &str = "model_id, model_name, drive_teeth_json, idler_teeth_1_json, \
    idler_teeth_2_json, layshaft_teeth_json, drive_shaft_bearing_roll_json, \
    layshaft_bearing_roll_json, fdr_teeth_json, fd_sel_json, ratios_json";

async fn list_models(State(pool): State<DbPool>) -> Result<Json<Vec<Model>>, StatusCode> {
    let rows = sqlx::query_as::<_, Model>(
        &format!("SELECT {MODEL_COLS} FROM models ORDER BY model_id"),
    )
    .fetch_all(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows))
}

async fn get_model(
    State(pool): State<DbPool>,
    Path(model_id): Path<String>,
) -> Result<Json<Model>, (StatusCode, Json<crate::types::ApiError>)> {
    let row = sqlx::query_as::<_, Model>(
        &format!("SELECT {MODEL_COLS} FROM models WHERE model_id = ?"),
    )
    .bind(&model_id)
    .fetch_optional(&pool)
    .await
    .map_err(|_| not_found("db error"))?
    .ok_or_else(|| not_found(format!("no model {model_id:?}")))?;
    Ok(Json(row))
}

async fn create_model(
    State(pool): State<DbPool>,
    Json(body): Json<ModelCreate>,
) -> Result<(StatusCode, Json<Model>), StatusCode> {
    let empty = "{}".to_string();
    sqlx::query(
        &format!("INSERT INTO models ({MODEL_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?,?)"),
    )
    .bind(&body.model_id).bind(&body.model_name)
    .bind(&body.drive_teeth_json).bind(&body.idler_teeth_1_json)
    .bind(body.idler_teeth_2_json.unwrap_or_else(|| empty.clone()))
    .bind(&body.layshaft_teeth_json)
    .bind(body.drive_shaft_bearing_roll_json.unwrap_or_else(|| empty.clone()))
    .bind(body.layshaft_bearing_roll_json.unwrap_or_else(|| empty.clone()))
    .bind(body.fdr_teeth_json.unwrap_or_else(|| empty.clone()))
    .bind(body.fd_sel_json.unwrap_or_else(|| empty.clone()))
    .bind(&body.ratios_json)
    .execute(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let row = sqlx::query_as::<_, Model>(
        &format!("SELECT {MODEL_COLS} FROM models WHERE model_id = ?"),
    )
    .bind(&body.model_id)
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(row)))
}

async fn delete_model(
    State(pool): State<DbPool>,
    Path(model_id): Path<String>,
) -> StatusCode {
    match sqlx::query("DELETE FROM models WHERE model_id = ?")
        .bind(&model_id)
        .execute(&pool)
        .await
    {
        Ok(r) if r.rows_affected() > 0 => StatusCode::NO_CONTENT,
        Ok(_) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/", get(list_models).post(create_model))
        .route("/:model_id", get(get_model).delete(delete_model))
        .with_state(pool)
}
