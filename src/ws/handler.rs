use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::verify_jwt,
    error::AppError,
    models::{ClientMessage, WsQuery},
    repository,
    state::AppState,
};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Path(room_id): Path<Uuid>,
    Query(query): Query<WsQuery>,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AppError> {

    let claims = verify_jwt(&query.token, &state.config.jwt_secret)?;
    if !repository::room_exists(&state.db, room_id).await? {
        return Err(AppError::NotFound("Room tidak ditemukan".to_string()));
    }

    Ok(ws.on_upgrade(move |socket| handle_socket(socket, state, room_id, claims.sub)))
}

async fn handle_socket(mut socket: WebSocket, state: AppState, room_id:Uuid, sender_id: Uuid) {
    // Subscribe channel broadcast milik WSHub
    let mut rx = state.hub.subscribe(room_id);
    let mut ping_interval = tokio::time::interval(std::time::Duration::from_secs(30));

    loop {
        tokio::select! {
            // Cab1. Menerima pesan broadcast dari WSHub -> kirim ke client ini
            broadcast_res = rx.recv() => {
                match broadcast_res {
                    Ok(msg) => {
                        if socket.send(Message::Text((&*msg).into())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                        eprintln!("Client {} tertinggal {} pesan", sender_id, skipped);
                        continue;
                    }
                    Err(_) => break,
                }
            }

            // Cab2. Menerima pesan dari client -> parse JSON, simpan DB, broadcast
            client_res = socket.recv() => {
                match client_res {
                    Some(Ok(Message::Text(text))) => {
                        let parsed = match serde_json::from_str::<ClientMessage>(&text) {
                            Ok(msg) => msg,
                            Err(e) => {
                                let err_msg = json!({
                                    "error": format!("Format JSON tidak valid: {}", e)
                                })
                                .to_string();
                                let _ = socket.send(Message::Text(err_msg.into())).await;
                                continue;
                            }
                        };

                        if parsed.content.trim().is_empty() {
                            let err_msg = json!({ "error": "Pesan tidak boleh kosong" }).to_string();
                            let _ = socket.send(Message::Text(err_msg.into())).await;
                            continue;
                        }

                        if parsed.content.chars().count() > 2000 {
                            let err_msg = json!({ "error": "Pesan maksimal 2000 karakter" }).to_string();
                            let _ = socket.send(Message::Text(err_msg.into())).await;
                            continue;
                        }

                        match repository::save_message(
                            &state.db,
                            room_id,
                            sender_id,
                            &parsed.content,
                        )
                        .await
                        {
                            Ok(saved) => {
                                if let Ok(json) = serde_json::to_string(&saved) {
                                    state.hub.broadcast(room_id, json);
                                }
                            }
                            Err(e) => {
                                eprintln!("Gagal menyimpan pesan ke DB: {:?}", e);
                                let err_msg = json!({ "error": "Gagal menyimpan pesan" }).to_string();
                                let _ = socket.send(Message::Text(err_msg.into())).await;
                            }
                        }
                    }

                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => {
                        println!("Client disconnected: {}", sender_id);
                        break;
                    }
                    _ => {}
                }
            }

            // Cab3: cek koneksi tiap 30 detik
            _ = ping_interval.tick() => {
                if socket.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
            }
        }
    }

    drop(rx);
    state.hub.cleanup_if_empty(room_id);
}
