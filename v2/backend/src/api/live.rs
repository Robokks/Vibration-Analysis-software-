use axum::{
    extract::{State, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use axum::extract::ws::{Message, WebSocket};
use crate::types::DbPool;

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(_pool): State<DbPool>,
) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    // Forward live frames from the pipeline broadcast channel
    let mut rx = crate::pipeline::live_relay::subscribe();
    while let Ok(frame) = rx.recv().await {
        if socket.send(Message::Text(frame.into())).await.is_err() {
            break;
        }
    }
}

pub fn router(pool: DbPool) -> Router {
    Router::new()
        .route("/ws", get(ws_handler))
        .with_state(pool)
}
