use serde::Serialize;

use crate::domain::tanda::{TandaRow, TipoServicio};

#[derive(Debug, Clone, Copy)]
pub struct DefinicionPaso {
    pub codigo: &'static str,
    pub orden: u8,
    pub titulo: &'static str,
    pub es_subpaso: bool,
    pub es_opcional: bool,
    pub padre_codigo: Option<&'static str>,
    pub accion_especial: Option<&'static str>,
}

/// Flujo exacto de 12 pasos + subpasos 2.1 (opcional) y 4.1 (apretado de válvulas).
pub const PASOS_FLUJO: &[DefinicionPaso] = &[
    DefinicionPaso {
        codigo: "1",
        orden: 1,
        titulo: "Despresurizar la tanda",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "2",
        orden: 2,
        titulo: "Quitar válvulas",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "2.1",
        orden: 3,
        titulo: "Pintar tanque del extintor (opcional si aplica)",
        es_subpaso: true,
        es_opcional: true,
        padre_codigo: Some("2"),
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "3",
        orden: 4,
        titulo: "Limpiar válvulas",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "4",
        orden: 5,
        titulo: "Colocar válvulas a cada extintor",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "4.1",
        orden: 6,
        titulo: "Apretar válvulas para mejor sellado",
        es_subpaso: true,
        es_opcional: false,
        padre_codigo: Some("4"),
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "5",
        orden: 7,
        titulo: "Presurizar extintores",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "6",
        orden: 8,
        titulo: "Checar fugas",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: Some("reportar_fuga"),
    },
    DefinicionPaso {
        codigo: "7",
        orden: 9,
        titulo: "Colocar seguros y cola de rata",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "8",
        orden: 10,
        titulo: "Etiquetar todos los equipos",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "9",
        orden: 11,
        titulo: "Colocar mangueras y accesorios",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "10",
        orden: 12,
        titulo: "Hologramear los equipos",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: None,
    },
    DefinicionPaso {
        codigo: "11",
        orden: 13,
        titulo: "Registrar tanda completa con rango de series de collarines y tipo de servicio",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: Some("registrar_series"),
    },
    DefinicionPaso {
        codigo: "12",
        orden: 14,
        titulo: "Entregar al condominio correspondiente",
        es_subpaso: false,
        es_opcional: false,
        padre_codigo: None,
        accion_especial: Some("entregar"),
    },
];

pub const PASOS_OBLIGATORIOS_ANTES_11: &[&str] = &[
    "1", "2", "3", "4", "4.1", "5", "6", "7", "8", "9", "10",
];

pub const PASOS_OBLIGATORIOS_ANTES_12: &[&str] = &[
    "1", "2", "3", "4", "4.1", "5", "6", "7", "8", "9", "10", "11",
];

pub fn buscar_definicion(codigo: &str) -> Option<&'static DefinicionPaso> {
    PASOS_FLUJO.iter().find(|p| p.codigo == codigo)
}

pub fn es_paso_toggle_libre(codigo: &str) -> bool {
    matches!(
        codigo,
        "1" | "2" | "2.1" | "3" | "4" | "4.1" | "5" | "6" | "7" | "8" | "9" | "10"
    )
}

/// Genera el recordatorio dinámico del Paso 4 conforme a la Regla de Negocio 1.
pub fn recordatorio_paso_4(tanda: &TandaRow) -> String {
    let collarines = tanda.collarines_requeridos();
    let servicio = tanda.servicio_collarin_etiqueta();
    let mes_anio = tanda.mes_anio_efectivo();

    if tanda.tipo_servicio == TipoServicio::Baja.as_str() {
        return "Tanda marcada como Baja: no requiere collarines ni número de serie.".to_string();
    }

    if collarines == 0 {
        return format!(
            "Esta tanda no tiene extintores PQS (0 collarines requeridos). Omitir collarín en CO2 ({}) y H2O ({}).",
            tanda.cantidad_co2, tanda.cantidad_h2o
        );
    }

    let sustantivo = if collarines == 1 {
        "extintor de PQS"
    } else {
        "extintores de PQS"
    };

    let extra_limpios = if tanda.cantidad_agentes_limpios > 0 {
        format!(
            " y agentes limpios ({})",
            tanda.cantidad_agentes_limpios
        )
    } else {
        String::new()
    };

    format!(
        "Colocar collarín con {}, {} y su número de serie a los {} {}; omitir en CO2 ({}), H2O ({}){}.",
        servicio,
        mes_anio,
        collarines,
        sustantivo,
        tanda.cantidad_co2,
        tanda.cantidad_h2o,
        extra_limpios
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct AgenteEtiqueta {
    pub clave: &'static str,
    pub nombre: &'static str,
    pub cantidad: i64,
    pub unidad: &'static str,
    pub lleva_collarin: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuiaEtiquetado {
    pub tipo_servicio: String,
    pub mes_anio: String,
    pub total_extintores: i64,
    pub observaciones_capacidades: String,
    pub agentes: Vec<AgenteEtiqueta>,
}

/// Genera la referencia visual del Paso 8 (solo Mes y Año MM/AAAA para perforación previa).
pub fn guia_etiquetado_paso_8(tanda: &TandaRow) -> GuiaEtiquetado {
    let mut agentes = Vec::new();
    let es_baja = tanda.tipo_servicio == TipoServicio::Baja.as_str();

    if tanda.cantidad_pqs > 0 {
        agentes.push(AgenteEtiqueta {
            clave: "PQS",
            nombre: "Polvo Químico Seco (PQS)",
            cantidad: tanda.cantidad_pqs,
            unidad: "kg",
            lleva_collarin: !es_baja,
        });
    }
    if tanda.cantidad_co2 > 0 {
        agentes.push(AgenteEtiqueta {
            clave: "CO2",
            nombre: "CO2 (Dióxido de Carbono)",
            cantidad: tanda.cantidad_co2,
            unidad: "lb",
            lleva_collarin: false,
        });
    }
    if tanda.cantidad_h2o > 0 {
        agentes.push(AgenteEtiqueta {
            clave: "H2O",
            nombre: "Agua (H2O)",
            cantidad: tanda.cantidad_h2o,
            unidad: "litros",
            lleva_collarin: false,
        });
    }
    if tanda.cantidad_agentes_limpios > 0 {
        agentes.push(AgenteEtiqueta {
            clave: "HFC",
            nombre: "Agentes Limpios (HFC-236 / similar)",
            cantidad: tanda.cantidad_agentes_limpios,
            unidad: "equipos",
            lleva_collarin: false,
        });
    }

    let tipo_servicio = if es_baja {
        "Baja".to_string()
    } else {
        tanda.servicio_collarin_etiqueta().to_string()
    };

    GuiaEtiquetado {
        tipo_servicio,
        mes_anio: tanda.mes_anio_efectivo(),
        total_extintores: tanda.total_extintores(),
        observaciones_capacidades: tanda.observaciones_capacidades.clone(),
        agentes,
    }
}
