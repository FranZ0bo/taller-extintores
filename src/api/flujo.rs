use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;

use crate::api::dto::{
    EntregarTandaReq, RegistrarSeriesReq, ReportarFugaReq, SiguienteSerieDto, TandaDetalleDto,
    TogglePasoReq,
};
use crate::api::extraer_operador;
use crate::db::flujo_repo;
use crate::error::AppResult;
use crate::state::AppState;
use crate::ws::events::WsEvent;

pub async fn toggle_paso(
    State(state): State<AppState>,
    Path((id, codigo)): Path<(String, String)>,
    headers: HeaderMap,
    Json(req): Json<TogglePasoReq>,
) -> AppResult<Json<TandaDetalleDto>> {
    let operador = extraer_operador(&headers);
    let completado = req.completado;

    let detalle =
        flujo_repo::toggle_paso(&state.db, &id, &codigo, req, operador.as_deref()).await?;

    state.emitir(WsEvent::PasoActualizado {
        tanda_id: detalle.tanda.id.clone(),
        ciclo: detalle.tanda.ciclo_actual,
        paso_codigo: codigo,
        completado,
        pasos_completados: detalle.tanda.pasos_completados,
        operador,
        actualizado_en: detalle.tanda.actualizado_en.clone(),
    });

    Ok(Json(detalle))
}

pub async fn reportar_fuga(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<ReportarFugaReq>,
) -> AppResult<Json<TandaDetalleDto>> {
    let operador = extraer_operador(&headers);
    let reinicio = req.reiniciar_desde_paso_1;

    let (detalle, incidencia) =
        flujo_repo::reportar_fuga(&state.db, &id, req, operador.as_deref()).await?;

    state.emitir(WsEvent::FugaReportada {
        tanda_id: detalle.tanda.id.clone(),
        incidencia,
        reinicio_flujo: reinicio,
        ciclo_actual: detalle.tanda.ciclo_actual,
        pasos_completados: detalle.tanda.pasos_completados,
    });

    Ok(Json(detalle))
}

pub async fn registrar_series(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<RegistrarSeriesReq>,
) -> AppResult<Json<TandaDetalleDto>> {
    let operador = extraer_operador(&headers);

    let detalle =
        flujo_repo::registrar_series(&state.db, &id, req, operador.as_deref()).await?;

    state.emitir(WsEvent::SeriesRegistradas {
        tanda_id: detalle.tanda.id.clone(),
        tipo_servicio_collarin: detalle.tanda.tipo_servicio_collarin.clone(),
        mes_anio_servicio: detalle.tanda.mes_anio_servicio.clone(),
        serie_inicio: detalle.tanda.serie_inicio,
        serie_fin: detalle.tanda.serie_fin,
        collarines_requeridos: detalle.tanda.collarines_requeridos,
        pasos_completados: detalle.tanda.pasos_completados,
    });

    Ok(Json(detalle))
}

pub async fn entregar(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<EntregarTandaReq>,
) -> AppResult<Json<TandaDetalleDto>> {
    let operador = extraer_operador(&headers);

    let detalle =
        flujo_repo::entregar_tanda(&state.db, &id, req, operador.as_deref()).await?;

    state.emitir(WsEvent::TandaEntregada {
        tanda_id: detalle.tanda.id.clone(),
        fecha_entrega: detalle.tanda.fecha_entrega.clone().unwrap_or_default(),
        estado: detalle.tanda.estado.clone(),
        pasos_completados: detalle.tanda.pasos_completados,
    });

    Ok(Json(detalle))
}

pub async fn siguiente_serie(
    State(state): State<AppState>,
) -> AppResult<Json<SiguienteSerieDto>> {
    let siguiente_serie_sugerida = flujo_repo::siguiente_serie_sugerida(&state.db).await?;
    Ok(Json(SiguienteSerieDto {
        siguiente_serie_sugerida,
    }))
}
