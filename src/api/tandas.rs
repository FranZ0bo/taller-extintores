use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::Deserialize;

use crate::api::dto::{ActualizarTandaReq, CrearTandaReq, TandaDetalleDto, TandaResumenDto};
use crate::api::extraer_operador;
use crate::db::tanda_repo;
use crate::error::AppResult;
use crate::state::AppState;
use crate::ws::events::WsEvent;

#[derive(Debug, Deserialize)]
pub struct ListarTandasQuery {
    pub estado: Option<String>,
    pub q: Option<String>,
}

pub async fn listar(
    State(state): State<AppState>,
    Query(query): Query<ListarTandasQuery>,
) -> AppResult<Json<Vec<TandaResumenDto>>> {
    let tandas = tanda_repo::listar_tandas(
        &state.db,
        query.estado.as_deref(),
        query.q.as_deref(),
    )
    .await?;
    Ok(Json(tandas))
}

pub async fn crear(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CrearTandaReq>,
) -> AppResult<(StatusCode, Json<TandaResumenDto>)> {
    let operador = extraer_operador(&headers);
    let creada = tanda_repo::crear_tanda(&state.db, req, operador.as_deref()).await?;

    state.emitir(WsEvent::TandaCreada {
        tanda: creada.clone(),
    });

    Ok((StatusCode::CREATED, Json(creada)))
}

pub async fn detalle(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<TandaDetalleDto>> {
    let det = tanda_repo::obtener_detalle(&state.db, &id).await?;
    Ok(Json(det))
}

pub async fn actualizar(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<ActualizarTandaReq>,
) -> AppResult<Json<TandaResumenDto>> {
    let operador = extraer_operador(&headers);
    let actualizada =
        tanda_repo::actualizar_tanda(&state.db, &id, req, operador.as_deref()).await?;

    state.emitir(WsEvent::TandaActualizada {
        tanda: actualizada.clone(),
    });

    Ok(Json(actualizada))
}
