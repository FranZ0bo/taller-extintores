pub mod auth;
pub mod clientes;
pub mod dto;
pub mod flujo;
pub mod tandas;

use std::path::Path;
use std::sync::atomic::Ordering;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::middleware;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::domain::fecha::{FechaLocal, MesAnio};
use crate::error::AppResult;
use crate::state::AppState;
use crate::ws::ws_handler;

pub fn extraer_operador(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-operador")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(60).collect())
}

#[derive(Serialize)]
struct HealthResp {
    estado: &'static str,
    fecha_servidor: String,
    mes_anio_actual: String,
    clientes_ws: usize,
    requiere_clave: bool,
}

async fn health(State(state): State<AppState>) -> AppResult<Json<HealthResp>> {
    sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&state.db)
        .await?;

    Ok(Json(HealthResp {
        estado: "ok",
        fecha_servidor: FechaLocal::hoy().to_dd_mm_aaaa(),
        mes_anio_actual: MesAnio::actual().to_mm_aaaa(),
        clientes_ws: state.ws_clientes.load(Ordering::SeqCst),
        requiere_clave: state.access_code.is_some(),
    }))
}

pub fn construir_router(state: AppState, frontend_dir: Option<&Path>) -> Router {
    let public_api = Router::new()
        .route("/health", get(health))
        .route("/auth/estado", get(auth::estado))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout));

    let protected_api = Router::new()
        .route("/clientes", get(clientes::sugerir))
        .route("/series/siguiente", get(flujo::siguiente_serie))
        .route("/tandas", get(tandas::listar).post(tandas::crear))
        .route("/tandas/{id}", get(tandas::detalle).patch(tandas::actualizar))
        .route("/tandas/{id}/pasos/{codigo}", patch(flujo::toggle_paso))
        .route("/tandas/{id}/fugas", post(flujo::reportar_fuga))
        .route("/tandas/{id}/registrar-series", post(flujo::registrar_series))
        .route("/tandas/{id}/entregar", post(flujo::entregar))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_auth,
        ));

    let api_router = public_api.merge(protected_api);

    let mut router = Router::new()
        .nest("/api", api_router)
        .route("/ws", get(ws_handler))
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http());

    if let Some(dir) = frontend_dir {
        let index_file = dir.join("index.html");
        let serve = ServeDir::new(dir).not_found_service(ServeFile::new(index_file));
        router = router.fallback_service(serve);
    }

    router
}
