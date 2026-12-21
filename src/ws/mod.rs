pub mod events;

use std::sync::atomic::Ordering;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::broadcast::error::RecvError;
use tokio::time::interval;

use crate::api::auth::validar_sesion;
use crate::state::AppState;
use crate::ws::events::{WsEnvelope, WsEvent};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    if let Err(err) = validar_sesion(&state, &headers).await {
        return err.into_response();
    }
    ws.on_upgrade(move |socket| manejar_conexion(socket, state))
}

async fn manejar_conexion(socket: WebSocket, state: AppState) {
    let activos = state.ws_clientes.fetch_add(1, Ordering::SeqCst) + 1;
    let mut rx = state.ws_tx.subscribe();

    let (mut sender, mut receiver) = socket.split();

    let saludo = WsEnvelope::nuevo(WsEvent::Conectado {
        clientes_conectados: activos,
    });
    if let Ok(json) = serde_json::to_string(&saludo) {
        if sender.send(Message::Text(json.into())).await.is_err() {
            state.ws_clientes.fetch_sub(1, Ordering::SeqCst);
            return;
        }
    }

    let mut reader_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) {
                break;
            }
        }
    });

    let mut keepalive = interval(Duration::from_secs(30));
    keepalive.tick().await;

    loop {
        tokio::select! {
            _ = &mut reader_task => {
                break;
            }
            _ = keepalive.tick() => {
                if sender.send(Message::Ping(Vec::new().into())).await.is_err() {
                    break;
                }
            }
            resultado = rx.recv() => {
                match resultado {
                    Ok(envelope) => {
                        if let Ok(json) = serde_json::to_string(&envelope) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Lagged(perdidos)) => {
                        tracing::warn!(perdidos, "Cliente WebSocket rezagado, solicitando resync");
                        let aviso = WsEnvelope::nuevo(WsEvent::ResyncRequerido {
                            motivo: format!("Se omitieron {} eventos por conexión lenta.", perdidos),
                        });
                        if let Ok(json) = serde_json::to_string(&aviso) {
                            if sender.send(Message::Text(json.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }

    reader_task.abort();
    state.ws_clientes.fetch_sub(1, Ordering::SeqCst);
}
