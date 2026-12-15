use axum::Router;
use crate::types::DbPool;

mod health;
mod models;
mod test_runs;
mod reports;
mod summaries;
mod dashboard;
mod live;
mod plc_state;

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .nest("/health", health::router())
        .nest("/models", models::router(pool.clone()))
        .nest("/test-runs", test_runs::router(pool.clone()))
        .nest("/reports", reports::router(pool.clone()))
        .nest("/summaries", summaries::router(pool.clone()))
        .nest("/dashboard", dashboard::router(pool.clone()))
        .nest("/live", live::router(pool.clone()))
        .nest("/plc-state", plc_state::router())
}
