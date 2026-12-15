use axum::{routing::get, Json, Router};
use crate::types::PlcState;

async fn get_plc_state() -> Json<PlcState> {
    Json(crate::pipeline::zmq_bridge::last_plc_state())
}

pub fn router() -> Router {
    Router::new().route("/", get(get_plc_state))
}
