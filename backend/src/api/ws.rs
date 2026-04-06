use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, Query, State, WebSocketUpgrade,
    },
    response::Response,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

use crate::{middleware::auth::Claims, AppState};

#[derive(Deserialize)]
pub struct WsQuery {
    pub token: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WsEvent {
    pub event: String,
    pub data: serde_json::Value,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path(board_id): Path<String>,
    Query(params): Query<WsQuery>,
) -> Response {
    // Validate JWT
    let claims = validate_token(&params.token, &state.config.jwt_secret);

    ws.on_upgrade(move |socket| handle_socket(socket, state, board_id, claims))
}

fn validate_token(token: &str, secret: &str) -> Option<Claims> {
    use jsonwebtoken::{decode, DecodingKey, Validation};

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .ok()
    .map(|d| d.claims)
}

async fn handle_socket(
    socket: WebSocket,
    state: AppState,
    board_id: String,
    claims: Option<Claims>,
) {
    if claims.is_none() {
        return; // Reject unauthenticated
    }

    let (mut sender, mut receiver) = socket.split();

    // Subscribe to board channel
    let mut rx = state.ws_rooms.subscribe(&board_id);

    // Task: forward broadcast events to this client
    let send_task = tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            let msg = serde_json::to_string(&event).unwrap_or_default();
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    // Receive from client (mostly pings / ignored)
    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Close(_) = msg {
            break;
        }
    }

    send_task.abort();
}

// Room manager
#[derive(Clone)]
pub struct WsRooms {
    inner: Arc<dashmap::DashMap<String, broadcast::Sender<WsEvent>>>,
}

impl WsRooms {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(dashmap::DashMap::new()),
        }
    }

    pub fn subscribe(&self, board_id: &str) -> broadcast::Receiver<WsEvent> {
        self.inner
            .entry(board_id.to_string())
            .or_insert_with(|| broadcast::channel(64).0)
            .value()
            .subscribe()
    }

    pub fn broadcast(&self, board_id: &str, event: WsEvent) {
        if let Some(tx) = self.inner.get(board_id) {
            let _ = tx.send(event);
        }
    }
}
