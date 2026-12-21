use chrono::Utc;
use serde::Serialize;

use crate::api::dto::{IncidenciaDto, TandaResumenDto};

#[derive(Debug, Clone, Serialize)]
pub struct WsEnvelope {
    #[serde(flatten)]
    pub evento: WsEvent,
    pub timestamp: String,
}

impl WsEnvelope {
    pub fn nuevo(evento: WsEvent) -> Self {
        Self {
            evento,
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum WsEvent {
    Conectado {
        clientes_conectados: usize,
    },
    TandaCreada {
        tanda: TandaResumenDto,
    },
    TandaActualizada {
        tanda: TandaResumenDto,
    },
    PasoActualizado {
        tanda_id: String,
        ciclo: i64,
        paso_codigo: String,
        completado: bool,
        pasos_completados: i64,
        operador: Option<String>,
        actualizado_en: String,
    },
    FugaReportada {
        tanda_id: String,
        incidencia: IncidenciaDto,
        reinicio_flujo: bool,
        ciclo_actual: i64,
        pasos_completados: i64,
    },
    SeriesRegistradas {
        tanda_id: String,
        tipo_servicio_collarin: Option<String>,
        mes_anio_servicio: String,
        serie_inicio: Option<i64>,
        serie_fin: Option<i64>,
        collarines_requeridos: i64,
        pasos_completados: i64,
    },
    TandaEntregada {
        tanda_id: String,
        fecha_entrega: String,
        estado: String,
        pasos_completados: i64,
    },
    ResyncRequerido {
        motivo: String,
    },
}
