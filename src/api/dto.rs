use serde::{Deserialize, Serialize};

use crate::domain::flujo::{buscar_definicion, guia_etiquetado_paso_8, recordatorio_paso_4, GuiaEtiquetado};
use crate::domain::tanda::{EventoRow, IncidenciaRow, PasoRow, TandaRow, TipoServicio, TipoServicioCollarin};
use crate::error::AppResult;

#[derive(Debug, Deserialize)]
pub struct CrearTandaReq {
    pub folio: String,
    pub cliente_nombre: String,
    #[serde(default)]
    pub cliente_ubicacion: String,
    pub tipo_servicio: TipoServicio,
    pub fecha_recoleccion: String,
    #[serde(default)]
    pub cantidad_pqs: i64,
    #[serde(default)]
    pub cantidad_co2: i64,
    #[serde(default)]
    pub cantidad_h2o: i64,
    #[serde(default)]
    pub cantidad_agentes_limpios: i64,
    #[serde(default)]
    pub observaciones_capacidades: String,
    #[serde(default)]
    pub extintores_rentados: i64,
    #[serde(default)]
    pub pruebas_hidrostaticas: i64,
    pub mes_anio_servicio: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ActualizarTandaReq {
    pub cliente_nombre: Option<String>,
    pub cliente_ubicacion: Option<String>,
    pub observaciones_capacidades: Option<String>,
    pub extintores_rentados: Option<i64>,
    pub pruebas_hidrostaticas: Option<i64>,
    pub mes_anio_servicio: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TogglePasoReq {
    pub completado: bool,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReportarFugaReq {
    pub descripcion: String,
    pub equipos_afectados: Option<i64>,
    #[serde(default = "default_true")]
    pub reiniciar_desde_paso_1: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct RegistrarSeriesReq {
    pub tipo_servicio_collarin: Option<TipoServicioCollarin>,
    pub mes_anio_servicio: String,
    pub serie_inicio: Option<i64>,
    pub serie_fin: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct EntregarTandaReq {
    pub fecha_entrega: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TandaResumenDto {
    pub id: String,
    pub folio: String,
    pub cliente_nombre: String,
    pub cliente_ubicacion: String,
    pub tipo_servicio: String,
    pub tipo_servicio_etiqueta: String,
    pub fecha_recoleccion: String,
    pub fecha_entrega: Option<String>,
    pub cantidad_pqs: i64,
    pub cantidad_co2: i64,
    pub cantidad_h2o: i64,
    pub cantidad_agentes_limpios: i64,
    pub total_extintores: i64,
    pub collarines_requeridos: i64,
    pub observaciones_capacidades: String,
    pub extintores_rentados: i64,
    pub pruebas_hidrostaticas: i64,
    pub tipo_servicio_collarin: Option<String>,
    pub mes_anio_servicio: String,
    pub serie_inicio: Option<i64>,
    pub serie_fin: Option<i64>,
    pub estado: String,
    pub ciclo_actual: i64,
    pub pasos_completados: i64,
    pub total_pasos: i64,
    pub total_fugas: i64,
    pub creado_en: String,
    pub actualizado_en: String,
}

impl TandaResumenDto {
    pub fn desde_row(row: &TandaRow, pasos_completados: i64, total_fugas: i64) -> AppResult<Self> {
        let tipo_enum = row.tipo_servicio_enum()?;
        Ok(Self {
            id: row.id.clone(),
            folio: row.folio.clone(),
            cliente_nombre: row.cliente_nombre.clone(),
            cliente_ubicacion: row.cliente_ubicacion.clone(),
            tipo_servicio: row.tipo_servicio.clone(),
            tipo_servicio_etiqueta: tipo_enum.etiqueta().to_string(),
            fecha_recoleccion: row.fecha_recoleccion_dd_mm_aaaa()?,
            fecha_entrega: row.fecha_entrega_dd_mm_aaaa()?,
            cantidad_pqs: row.cantidad_pqs,
            cantidad_co2: row.cantidad_co2,
            cantidad_h2o: row.cantidad_h2o,
            cantidad_agentes_limpios: row.cantidad_agentes_limpios,
            total_extintores: row.total_extintores(),
            collarines_requeridos: row.collarines_requeridos(),
            observaciones_capacidades: row.observaciones_capacidades.clone(),
            extintores_rentados: row.extintores_rentados,
            pruebas_hidrostaticas: row.pruebas_hidrostaticas,
            tipo_servicio_collarin: row.tipo_servicio_collarin.clone(),
            mes_anio_servicio: row.mes_anio_efectivo(),
            serie_inicio: row.serie_inicio,
            serie_fin: row.serie_fin,
            estado: row.estado.clone(),
            ciclo_actual: row.ciclo_actual,
            pasos_completados,
            total_pasos: 12,
            total_fugas,
            creado_en: row.creado_en.clone(),
            actualizado_en: row.actualizado_en.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PasoChecklistDto {
    pub codigo: String,
    pub orden: u8,
    pub titulo: String,
    pub es_subpaso: bool,
    pub es_opcional: bool,
    pub padre_codigo: Option<String>,
    pub accion_especial: Option<String>,
    pub completado: bool,
    pub completado_por: Option<String>,
    pub completado_en: Option<String>,
    pub notas: String,
    pub recordatorio_dinamico: Option<String>,
}

impl PasoChecklistDto {
    pub fn desde_row(row: &PasoRow, tanda: &TandaRow) -> Self {
        let def = buscar_definicion(&row.paso_codigo);
        let recordatorio = if row.paso_codigo == "4" {
            Some(recordatorio_paso_4(tanda))
        } else {
            None
        };

        Self {
            codigo: row.paso_codigo.clone(),
            orden: def.map(|d| d.orden).unwrap_or(99),
            titulo: def
                .map(|d| d.titulo.to_string())
                .unwrap_or_else(|| format!("Paso {}", row.paso_codigo)),
            es_subpaso: row.es_subpaso != 0,
            es_opcional: row.es_opcional != 0,
            padre_codigo: def.and_then(|d| d.padre_codigo.map(str::to_string)),
            accion_especial: def.and_then(|d| d.accion_especial.map(str::to_string)),
            completado: row.completado != 0,
            completado_por: row.completado_por.clone(),
            completado_en: row.completado_en.clone(),
            notas: row.notas.clone(),
            recordatorio_dinamico: recordatorio,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CicloHistorialDto {
    pub ciclo: i64,
    pub pasos: Vec<PasoChecklistDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IncidenciaDto {
    pub id: String,
    pub tanda_id: String,
    pub ciclo_origen: i64,
    pub paso_codigo: String,
    pub tipo: String,
    pub descripcion: String,
    pub equipos_afectados: Option<i64>,
    pub reinicio_flujo: bool,
    pub nuevo_ciclo: Option<i64>,
    pub reportado_por: Option<String>,
    pub creado_en: String,
}

impl From<IncidenciaRow> for IncidenciaDto {
    fn from(r: IncidenciaRow) -> Self {
        Self {
            id: r.id,
            tanda_id: r.tanda_id,
            ciclo_origen: r.ciclo_origen,
            paso_codigo: r.paso_codigo,
            tipo: r.tipo,
            descripcion: r.descripcion,
            equipos_afectados: r.equipos_afectados,
            reinicio_flujo: r.reinicio_flujo != 0,
            nuevo_ciclo: r.nuevo_ciclo,
            reportado_por: r.reportado_por,
            creado_en: r.creado_en,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TandaDetalleDto {
    pub tanda: TandaResumenDto,
    pub checklist_actual: Vec<PasoChecklistDto>,
    pub guia_etiquetado: GuiaEtiquetado,
    pub historial_ciclos: Vec<CicloHistorialDto>,
    pub incidencias: Vec<IncidenciaDto>,
    pub eventos: Vec<EventoRow>,
    pub puede_registrar_series: bool,
    pub puede_entregar: bool,
}

impl TandaDetalleDto {
    pub fn construir(
        row: &TandaRow,
        todos_los_pasos: Vec<PasoRow>,
        incidencias: Vec<IncidenciaRow>,
        eventos: Vec<EventoRow>,
    ) -> AppResult<Self> {
        let mut actuales_rows = Vec::new();
        let mut historicos_por_ciclo: std::collections::BTreeMap<i64, Vec<PasoChecklistDto>> =
            std::collections::BTreeMap::new();

        for p in todos_los_pasos {
            if p.ciclo == row.ciclo_actual {
                actuales_rows.push(p);
            } else {
                historicos_por_ciclo
                    .entry(p.ciclo)
                    .or_default()
                    .push(PasoChecklistDto::desde_row(&p, row));
            }
        }

        let pasos_completados = actuales_rows
            .iter()
            .filter(|p| p.es_subpaso == 0 && p.completado != 0)
            .count() as i64;

        let puede_registrar_series = crate::domain::validaciones::verificar_pasos_previos(
            &actuales_rows,
            crate::domain::flujo::PASOS_OBLIGATORIOS_ANTES_11,
            "11",
        )
        .is_ok()
            && row.estado == "en_proceso";

        let puede_entregar = crate::domain::validaciones::verificar_pasos_previos(
            &actuales_rows,
            crate::domain::flujo::PASOS_OBLIGATORIOS_ANTES_12,
            "12",
        )
        .is_ok()
            && row.estado == "en_proceso";

        let mut checklist_actual: Vec<PasoChecklistDto> = actuales_rows
            .iter()
            .map(|p| PasoChecklistDto::desde_row(p, row))
            .collect();
        checklist_actual.sort_by_key(|p| p.orden);

        let historial_ciclos: Vec<CicloHistorialDto> = historicos_por_ciclo
            .into_iter()
            .rev()
            .map(|(ciclo, mut pasos)| {
                pasos.sort_by_key(|p| p.orden);
                CicloHistorialDto { ciclo, pasos }
            })
            .collect();

        let total_fugas = incidencias.iter().filter(|i| i.tipo == "fuga").count() as i64;
        let tanda = TandaResumenDto::desde_row(row, pasos_completados, total_fugas)?;
        let guia_etiquetado = guia_etiquetado_paso_8(row);

        Ok(Self {
            tanda,
            checklist_actual,
            guia_etiquetado,
            historial_ciclos,
            incidencias: incidencias.into_iter().map(IncidenciaDto::from).collect(),
            eventos,
            puede_registrar_series,
            puede_entregar,
        })
    }
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ClienteSugeridoDto {
    pub cliente_nombre: String,
    pub cliente_ubicacion: String,
    pub total_tandas: i64,
}

#[derive(Debug, Serialize)]
pub struct SiguienteSerieDto {
    pub siguiente_serie_sugerida: i64,
}
