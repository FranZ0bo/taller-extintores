use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::domain::fecha::{FechaLocal, MesAnio};
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoServicio {
    Mantenimiento,
    Recarga,
    Baja,
}

impl TipoServicio {
    pub fn as_str(self) -> &'static str {
        match self {
            TipoServicio::Mantenimiento => "mantenimiento",
            TipoServicio::Recarga => "recarga",
            TipoServicio::Baja => "baja",
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            TipoServicio::Mantenimiento => "Mantenimiento",
            TipoServicio::Recarga => "Recarga",
            TipoServicio::Baja => "Baja",
        }
    }

    pub fn from_db(raw: &str) -> AppResult<Self> {
        match raw {
            "mantenimiento" => Ok(TipoServicio::Mantenimiento),
            "recarga" => Ok(TipoServicio::Recarga),
            "baja" => Ok(TipoServicio::Baja),
            other => Err(AppError::Validacion(format!(
                "Tipo de servicio inválido: '{}'. Valores permitidos: mantenimiento, recarga, baja.",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoServicioCollarin {
    Mantenimiento,
    Recarga,
}

impl TipoServicioCollarin {
    pub fn as_str(self) -> &'static str {
        match self {
            TipoServicioCollarin::Mantenimiento => "mantenimiento",
            TipoServicioCollarin::Recarga => "recarga",
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            TipoServicioCollarin::Mantenimiento => "Mantenimiento",
            TipoServicioCollarin::Recarga => "Recarga",
        }
    }

    pub fn from_db(raw: &str) -> AppResult<Self> {
        match raw {
            "mantenimiento" => Ok(TipoServicioCollarin::Mantenimiento),
            "recarga" => Ok(TipoServicioCollarin::Recarga),
            other => Err(AppError::Validacion(format!(
                "Tipo de servicio de collarín inválido: '{}'. Debe ser mantenimiento o recarga.",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoTanda {
    EnProceso,
    Finalizada,
}

impl EstadoTanda {
    pub fn as_str(self) -> &'static str {
        match self {
            EstadoTanda::EnProceso => "en_proceso",
            EstadoTanda::Finalizada => "finalizada",
        }
    }

    pub fn from_db(raw: &str) -> AppResult<Self> {
        match raw {
            "en_proceso" => Ok(EstadoTanda::EnProceso),
            "finalizada" => Ok(EstadoTanda::Finalizada),
            other => Err(AppError::Validacion(format!(
                "Estado de tanda inválido: '{}'.",
                other
            ))),
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct TandaRow {
    pub id: String,
    pub folio: String,
    pub cliente_nombre: String,
    pub cliente_ubicacion: String,
    pub tipo_servicio: String,
    pub fecha_recoleccion: String,
    pub fecha_entrega: Option<String>,
    pub cantidad_pqs: i64,
    pub cantidad_co2: i64,
    pub cantidad_h2o: i64,
    pub cantidad_agentes_limpios: i64,
    pub observaciones_capacidades: String,
    pub extintores_rentados: i64,
    pub pruebas_hidrostaticas: i64,
    pub tipo_servicio_collarin: Option<String>,
    pub mes_anio_servicio: Option<String>,
    pub serie_inicio: Option<i64>,
    pub serie_fin: Option<i64>,
    pub estado: String,
    pub ciclo_actual: i64,
    pub creado_en: String,
    pub actualizado_en: String,
}

impl TandaRow {
    pub fn tipo_servicio_enum(&self) -> AppResult<TipoServicio> {
        TipoServicio::from_db(&self.tipo_servicio)
    }

    pub fn tipo_servicio_collarin_enum(&self) -> AppResult<Option<TipoServicioCollarin>> {
        match &self.tipo_servicio_collarin {
            Some(v) => Ok(Some(TipoServicioCollarin::from_db(v)?)),
            None => Ok(None),
        }
    }

    pub fn estado_enum(&self) -> AppResult<EstadoTanda> {
        EstadoTanda::from_db(&self.estado)
    }

    pub fn total_extintores(&self) -> i64 {
        self.cantidad_pqs + self.cantidad_co2 + self.cantidad_h2o + self.cantidad_agentes_limpios
    }

    /// Regla de negocio 1:
    /// Solo los extintores PQS en Mantenimiento o Recarga llevan collarín y número de serie.
    /// CO2, H2O y bajas NO llevan collarín ni número de serie.
    pub fn collarines_requeridos(&self) -> i64 {
        if self.tipo_servicio == TipoServicio::Baja.as_str() {
            0
        } else {
            self.cantidad_pqs
        }
    }

    pub fn fecha_recoleccion_dd_mm_aaaa(&self) -> AppResult<String> {
        Ok(FechaLocal::from_iso(&self.fecha_recoleccion)?.to_dd_mm_aaaa())
    }

    pub fn fecha_entrega_dd_mm_aaaa(&self) -> AppResult<Option<String>> {
        match &self.fecha_entrega {
            Some(iso) => Ok(Some(FechaLocal::from_iso(iso)?.to_dd_mm_aaaa())),
            None => Ok(None),
        }
    }

    pub fn mes_anio_efectivo(&self) -> String {
        if let Some(ma) = &self.mes_anio_servicio {
            if MesAnio::parse_mm_aaaa(ma).is_ok() {
                return ma.clone();
            }
        }
        MesAnio::actual().to_mm_aaaa()
    }

    pub fn servicio_collarin_etiqueta(&self) -> &'static str {
        if let Some(ref c) = self.tipo_servicio_collarin {
            if let Ok(parsed) = TipoServicioCollarin::from_db(c) {
                return parsed.etiqueta();
            }
        }
        match self.tipo_servicio.as_str() {
            "recarga" => "Recarga",
            _ => "Mantenimiento",
        }
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct PasoRow {
    pub id: String,
    pub tanda_id: String,
    pub ciclo: i64,
    pub paso_codigo: String,
    pub es_subpaso: i64,
    pub es_opcional: i64,
    pub completado: i64,
    pub completado_por: Option<String>,
    pub completado_en: Option<String>,
    pub notas: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct IncidenciaRow {
    pub id: String,
    pub tanda_id: String,
    pub ciclo_origen: i64,
    pub paso_codigo: String,
    pub tipo: String,
    pub descripcion: String,
    pub equipos_afectados: Option<i64>,
    pub reinicio_flujo: i64,
    pub nuevo_ciclo: Option<i64>,
    pub reportado_por: Option<String>,
    pub creado_en: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct EventoRow {
    pub id: String,
    pub tanda_id: String,
    pub tipo_evento: String,
    pub resumen: String,
    pub operador: Option<String>,
    pub creado_en: String,
}
