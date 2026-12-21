use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use tokio::sync::broadcast;

use crate::db::DbPool;
use crate::ws::events::{WsEnvelope, WsEvent};

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
    pub ws_tx: broadcast::Sender<WsEnvelope>,
    pub ws_clientes: Arc<AtomicUsize>,
    pub access_code: Option<String>,
}

impl AppState {
    pub fn nuevo(db: DbPool) -> Self {
        Self::con_clave(db, None)
    }

    pub fn con_clave(db: DbPool, access_code: Option<String>) -> Self {
        let (ws_tx, _) = broadcast::channel(256);
        Self {
            db,
            ws_tx,
            ws_clientes: Arc::new(AtomicUsize::new(0)),
            access_code,
        }
    }

    pub fn emitir(&self, evento: WsEvent) {
        let _ = self.ws_tx.send(WsEnvelope::nuevo(evento));
    }
}
