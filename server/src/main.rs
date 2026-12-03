//! `codock-server` — Ultra-lightweight Pure-Rust WebSocket Room Hub for Codock Multiplayer.
//!
//! Endpoints:
//! - `GET /health` -> JSON telemetry (`status`, `version`, `online_sessions`, `active_rooms`, `registered_players`)
//! - `GET /ws`     -> WebSocket JSON Protocol v1 (`ClientMsg` / `ServerMsg`)
//!
//! Designed to run cleanly inside ~15-45 MB RAM on Ubuntu 24 VPS behind Cloudflare Tunnel (`wss://`).

mod db;
mod hub;
mod protocol;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use db::ServerDb;
use futures_util::{SinkExt, StreamExt};
use hub::{now_unix, RoomHub};
use protocol::{ClientMsg, ServerMsg, PROTOCOL_VERSION};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;

struct AppState {
    hub: RoomHub,
    db: ServerDb,
    started_at: Instant,
}

#[tokio::main]
async fn main() {
    let bind_addr =
        std::env::var("CODOCK_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let db_path = std::env::var("CODOCK_DB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data/codock_mp.db"));

    let db = ServerDb::open(&db_path).expect("failed to initialize SQLite WAL database");
    let state = Arc::new(AppState {
        hub: RoomHub::new(),
        db,
        started_at: Instant::now(),
    });

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/ws", get(ws_upgrade_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("failed to bind TCP listener");
    println!(
        "codock-server v{} listening on {} (db: {})",
        env!("CARGO_PKG_VERSION"),
        bind_addr,
        db_path.display()
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
    println!("codock-server shutting down cleanly...");
}

async fn health_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let (sessions, rooms) = state.hub.metrics();
    (
        [(axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")],
        Json(json!({
            "status": "ok",
            "service": "codock-server",
            "version": env!("CARGO_PKG_VERSION"),
            "protocol": PROTOCOL_VERSION,
            "uptime_secs": state.started_at.elapsed().as_secs(),
            "online_sessions": sessions,
            "active_rooms": rooms,
            "registered_players": state.db.total_registered_players(),
        })),
    )
}

async fn ws_upgrade_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.max_message_size(16 * 1024)
        .on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut ws_tx, mut ws_rx) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<ServerMsg>();

    let session_id = format!("s-{:016x}", fastrand::u64(..));
    let mut authed = false;

    // Outgoing writer task
    let writer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&msg) {
                if ws_tx.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(frame)) = ws_rx.next().await {
        match frame {
            Message::Text(text) => {
                let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) else {
                    let _ = tx.send(ServerMsg::Error {
                        code: "bad_json".to_string(),
                        message: "Malformed message.".to_string(),
                    });
                    continue;
                };

                if !authed {
                    match msg {
                        ClientMsg::Hello {
                            protocol,
                            player_id,
                            nickname,
                            auth_provider,
                            appearance,
                            ..
                        } => {
                            if protocol != PROTOCOL_VERSION {
                                let _ = tx.send(ServerMsg::Error {
                                    code: "protocol_mismatch".to_string(),
                                    message: format!("Expected protocol v{PROTOCOL_VERSION}."),
                                });
                                break;
                            }
                            let clean_id = protocol::sanitize_line(&player_id, 64);
                            if clean_id.is_empty() {
                                break;
                            }
                            let provider = if auth_provider == "google" {
                                "google"
                            } else {
                                "guest"
                            };
                            let nick = {
                                let s = protocol::sanitize_line(&nickname, 16);
                                if s.is_empty() {
                                    "Angler".to_string()
                                } else {
                                    s
                                }
                            };
                            let tier = state.db.upsert_player(&clean_id, provider, &nick, now_unix());
                            let public_rooms = state.hub.register_session(
                                session_id.clone(),
                                clean_id,
                                nick,
                                tier.clone(),
                                appearance,
                                tx.clone(),
                            );
                            authed = true;
                            let _ = tx.send(ServerMsg::Welcome {
                                session_id: session_id.clone(),
                                server_time_unix: now_unix(),
                                player_tier: tier,
                                public_rooms,
                            });
                        }
                        _ => {
                            let _ = tx.send(ServerMsg::Error {
                                code: "hello_required".to_string(),
                                message: "Send hello first.".to_string(),
                            });
                        }
                    }
                    continue;
                }

                match msg {
                    ClientMsg::Hello { .. } => {}
                    ClientMsg::ListPublicRooms => {
                        let rooms = state.hub.list_public_rooms();
                        let _ = tx.send(ServerMsg::PublicRoomsList { rooms });
                    }
                    ClientMsg::CreateRoom {
                        biome_id,
                        is_public,
                        max_members,
                    } => state
                        .hub
                        .create_room(&session_id, biome_id, is_public, max_members),
                    ClientMsg::JoinRoom { room_code } => state.hub.join_room(&session_id, &room_code),
                    ClientMsg::LeaveRoom => state.hub.leave_room(&session_id),
                    ClientMsg::HostSwitchBiome { biome_id } => {
                        state.hub.host_switch_biome(&session_id, biome_id)
                    }
                    ClientMsg::HostToggleLock => state.hub.host_toggle_lock(&session_id),
                    ClientMsg::HostKick { target_player_id } => {
                        state.hub.host_kick(&session_id, &target_player_id)
                    }
                    ClientMsg::UpdatePose {
                        fishing_phase,
                        is_focusing,
                        public_goal,
                        appearance,
                    } => state.hub.update_pose(
                        &session_id,
                        fishing_phase,
                        is_focusing,
                        public_goal,
                        appearance,
                    ),
                    ClientMsg::ReportCatch {
                        fish_id,
                        weight_g,
                        grade,
                        bait,
                    } => state
                        .hub
                        .report_catch(&session_id, fish_id, weight_g, grade, bait),
                    ClientMsg::SendEmote { emote_id } => state.hub.send_emote(&session_id, emote_id),
                    ClientMsg::SendQuickPhrase { phrase_id } => {
                        state.hub.send_chat(&session_id, "", Some(phrase_id))
                    }
                    ClientMsg::SendChat { text } => state.hub.send_chat(&session_id, &text, None),
                    ClientMsg::Ping { ts_unix } => {
                        let _ = tx.send(ServerMsg::Pong { ts_unix });
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }

    if authed {
        state.hub.disconnect_session(&session_id);
    }
    writer.abort();
}
