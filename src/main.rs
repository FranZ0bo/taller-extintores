use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use taller_extintores::api::construir_router;
use taller_extintores::config::Config;
use taller_extintores::db::conectar_y_migrar;
use taller_extintores::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("taller_extintores=info,tower_http=info")),
        )
        .init();

    let cfg = Config::from_env();
    tracing::info!(database_url = %cfg.database_url, "Conectando a base de datos SQLite...");

    let db = conectar_y_migrar(&cfg.database_url)
        .await
        .expect("No se pudo inicializar la base de datos SQLite y sus migraciones");

    let tiene_clave = cfg.access_code.is_some();
    let state = AppState::con_clave(db, cfg.access_code);
    let app = construir_router(state, Some(cfg.frontend_dir.as_path()));

    let listener = TcpListener::bind(&cfg.bind_addr)
        .await
        .expect("No se pudo abrir el puerto configurado en BIND_ADDR");

    tracing::info!(
        addr = %cfg.bind_addr,
        frontend = %cfg.frontend_dir.display(),
        protegido_con_clave = tiene_clave,
        "Servidor Taller de Extintores activo"
    );

    axum::serve(listener, app)
        .await
        .expect("Error ejecutando servidor HTTP Axum");
}
