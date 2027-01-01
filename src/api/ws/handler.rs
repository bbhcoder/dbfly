use crate::api::http::dto::AppState;
use crate::api::ws::hub::WsHub;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::IntoResponse;

pub async fn ws_cluster(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path(cid): Path<String>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| serve_socket(socket, state.hub, cid))
}

pub async fn ws_db(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path((cid, db)): Path<(String, String)>,
) -> impl IntoResponse {
    let topic = format!("{cid}/{db}");
    ws.on_upgrade(move |socket| serve_socket(socket, state.hub, topic))
}

pub async fn ws_table(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path((cid, db, table)): Path<(String, String, String)>,
) -> impl IntoResponse {
    let topic = format!("{cid}/{db}/{table}");
    ws.on_upgrade(move |socket| serve_socket(socket, state.hub, topic))
}

async fn serve_socket(mut socket: WebSocket, hub: WsHub, topic: String) {
    let mut rx = hub.subscribe(&topic);
    while let Ok(event) = rx.recv().await {
        if let Ok(text) = serde_json::to_string(&event) {
            if socket.send(Message::Text(text)).await.is_err() {
                break;
            }
        }
    }
}
