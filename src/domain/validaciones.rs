use std::collections::HashSet;

use crate::domain::fecha::{FechaLocal, MesAnio};
use crate::domain::flujo::{PASOS_OBLIGATORIOS_ANTES_11, PASOS_OBLIGATORIOS_ANTES_12};
use crate::domain::tanda::{EstadoTanda, PasoRow, TandaRow, TipoServicioCollarin};
use crate::error::{AppError, AppResult};

pub fn validar_cantidades(
    pqs: i64,
    co2: i64,
    h2o: i64,
    agentes_limpios: i64,
    rentados: i64,
    pruebas_hidrostaticas: i64,
) -> AppResult<i64> {
    if pqs < 0 || co2 < 0 || h2o < 0 || agentes_limpios < 0 {
        return Err(AppError::Validacion(
            "Las cantidades de extintores no pueden ser negativas.".to_string(),
        ));
    }
    if rentados < 0 || pruebas_hidrostaticas < 0 {
        return Err(AppError::Validacion(
            "Los extintores rentados y pruebas hidrostáticas no pueden ser negativos.".to_string(),
        ));
    }

    let total = pqs + co2 + h2o + agentes_limpios;
    if total <= 0 {
        return Err(AppError::Validacion(
            "La tanda debe incluir al menos 1 extintor (PQS, CO2, H2O o Agentes Limpios)."
                .to_string(),
        ));
    }

    if pruebas_hidrostaticas > total {
        return Err(AppError::Validacion(format!(
            "Las pruebas hidrostáticas ({}) no pueden superar el total de extintores ({}).",
            pruebas_hidrostaticas, total
        )));
    }

    Ok(total)
}

pub fn verificar_tanda_abierta(tanda: &TandaRow) -> AppResult<()> {
    if tanda.estado_enum()? == EstadoTanda::Finalizada {
        return Err(AppError::ReglaNegocio(
            "Esta tanda ya fue entregada y archivada; no se puede modificar su flujo.".to_string(),
        ));
    }
    Ok(())
}

pub fn verificar_pasos_previos(
    pasos_ciclo_actual: &[PasoRow],
    requeridos: &[&str],
    paso_objetivo: &str,
) -> AppResult<()> {
    let completados: HashSet<&str> = pasos_ciclo_actual
        .iter()
        .filter(|p| p.completado != 0)
        .map(|p| p.paso_codigo.as_str())
        .collect();

    let faltantes: Vec<&str> = requeridos
        .iter()
        .copied()
        .filter(|req| !completados.contains(req))
        .collect();

    if !faltantes.is_empty() {
        return Err(AppError::ReglaNegocio(format!(
            "No se puede completar el paso {}. Faltan por completar los pasos: {}.",
            paso_objetivo,
            faltantes.join(", ")
        )));
    }

    Ok(())
}

pub struct ValidacionSeriesOk {
    pub tipo_servicio_collarin: Option<TipoServicioCollarin>,
    pub mes_anio_servicio: String,
    pub serie_inicio: Option<i64>,
    pub serie_fin: Option<i64>,
}

/// Valida las reglas críticas del Paso 11:
/// - Pasos 1..10 y 4.1 completados.
/// - Mes y año MM/AAAA válido.
/// - Si requiere collarines (PQS > 0 y no es Baja): serie_inicio..=serie_fin obligatorio y exacto.
/// - Si requiere 0 collarines (solo CO2/H2O o Baja): no permite asignar rango de series.
pub fn validar_registro_series(
    tanda: &TandaRow,
    pasos_ciclo_actual: &[PasoRow],
    tipo_servicio_collarin: Option<TipoServicioCollarin>,
    mes_anio_raw: &str,
    serie_inicio: Option<i64>,
    serie_fin: Option<i64>,
) -> AppResult<ValidacionSeriesOk> {
    verificar_tanda_abierta(tanda)?;
    verificar_pasos_previos(pasos_ciclo_actual, PASOS_OBLIGATORIOS_ANTES_11, "11")?;

    let mes_anio = MesAnio::parse_mm_aaaa(mes_anio_raw)?.to_mm_aaaa();
    let requeridos = tanda.collarines_requeridos();

    if requeridos == 0 {
        if serie_inicio.is_some() || serie_fin.is_some() {
            return Err(AppError::ReglaNegocio(
                "Esta tanda requiere 0 collarines (no incluye PQS elegibles); deja vacíos serie_inicio y serie_fin."
                    .to_string(),
            ));
        }

        return Ok(ValidacionSeriesOk {
            tipo_servicio_collarin,
            mes_anio_servicio: mes_anio,
            serie_inicio: None,
            serie_fin: None,
        });
    }

    let servicio = tipo_servicio_collarin.ok_or_else(|| {
        AppError::Validacion(
            "Debes indicar el tipo de servicio del collarín (Mantenimiento o Recarga).".to_string(),
        )
    })?;

    let (inicio, fin) = match (serie_inicio, serie_fin) {
        (Some(i), Some(f)) => (i, f),
        _ => {
            return Err(AppError::Validacion(format!(
                "Debes capturar serie_inicio y serie_fin para los {} extintores PQS que llevan collarín.",
                requeridos
            )));
        }
    };

    if inicio <= 0 || fin <= 0 {
        return Err(AppError::Validacion(
            "Los números de serie deben ser enteros mayores a 0.".to_string(),
        ));
    }

    if fin < inicio {
        return Err(AppError::Validacion(format!(
            "serie_fin ({}) no puede ser menor que serie_inicio ({}).",
            fin, inicio
        )));
    }

    let cantidad_en_rango = fin - inicio + 1;
    if cantidad_en_rango != requeridos {
        return Err(AppError::ReglaNegocio(format!(
            "El rango de series {} a {} cubre {} collarines, pero la tanda requiere exactamente {} (solo equipos PQS).",
            inicio, fin, cantidad_en_rango, requeridos
        )));
    }

    Ok(ValidacionSeriesOk {
        tipo_servicio_collarin: Some(servicio),
        mes_anio_servicio: mes_anio,
        serie_inicio: Some(inicio),
        serie_fin: Some(fin),
    })
}

/// Valida las reglas críticas del Paso 12:
/// - Todos los pasos 1..11 y 4.1 completados.
/// - Fecha de entrega válida DD/MM/AAAA y >= fecha de recolección.
pub fn validar_entrega(
    tanda: &TandaRow,
    pasos_ciclo_actual: &[PasoRow],
    fecha_entrega_raw: &str,
) -> AppResult<FechaLocal> {
    verificar_tanda_abierta(tanda)?;
    verificar_pasos_previos(pasos_ciclo_actual, PASOS_OBLIGATORIOS_ANTES_12, "12")?;

    let fecha_entrega = FechaLocal::parse_dd_mm_aaaa(fecha_entrega_raw)?;
    let fecha_recoleccion = FechaLocal::from_iso(&tanda.fecha_recoleccion)?;

    if fecha_entrega < fecha_recoleccion {
        return Err(AppError::ReglaNegocio(format!(
            "La fecha de entrega ({}) no puede ser anterior a la fecha de recolección ({}).",
            fecha_entrega.to_dd_mm_aaaa(),
            fecha_recoleccion.to_dd_mm_aaaa()
        )));
    }

    Ok(fecha_entrega)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::flujo::PASOS_FLUJO;

    fn mock_tanda(pqs: i64, co2: i64, tipo: &str) -> TandaRow {
        TandaRow {
            id: "t1".into(),
            folio: "0145".into(),
            cliente_nombre: "Residencial Norte".into(),
            cliente_ubicacion: "Torre B".into(),
            tipo_servicio: tipo.into(),
            fecha_recoleccion: "2026-12-10".into(),
            fecha_entrega: None,
            cantidad_pqs: pqs,
            cantidad_co2: co2,
            cantidad_h2o: 2,
            cantidad_agentes_limpios: 0,
            observaciones_capacidades: "".into(),
            extintores_rentados: 0,
            pruebas_hidrostaticas: 0,
            tipo_servicio_collarin: None,
            mes_anio_servicio: None,
            serie_inicio: None,
            serie_fin: None,
            estado: "en_proceso".into(),
            ciclo_actual: 1,
            creado_en: "2026-12-10T10:00:00Z".into(),
            actualizado_en: "2026-12-10T10:00:00Z".into(),
        }
    }

    fn mock_pasos_completados(hasta_codigo: &[&str]) -> Vec<PasoRow> {
        let set: HashSet<&str> = hasta_codigo.iter().copied().collect();
        PASOS_FLUJO
            .iter()
            .map(|def| PasoRow {
                id: format!("p-{}", def.codigo),
                tanda_id: "t1".into(),
                ciclo: 1,
                paso_codigo: def.codigo.into(),
                es_subpaso: i64::from(def.es_subpaso),
                es_opcional: i64::from(def.es_opcional),
                completado: i64::from(set.contains(def.codigo)),
                completado_por: None,
                completado_en: None,
                notas: String::new(),
            })
            .collect()
    }

    #[test]
    fn valida_rango_exacto_solo_pqs() {
        let tanda = mock_tanda(5, 3, "mantenimiento");
        let pasos = mock_pasos_completados(PASOS_OBLIGATORIOS_ANTES_11);

        // 5 PQS -> 1001..=1005 (5 collarines exactos, ignora CO2 y H2O)
        let ok = validar_registro_series(
            &tanda,
            &pasos,
            Some(TipoServicioCollarin::Mantenimiento),
            "12/2026",
            Some(1001),
            Some(1005),
        );
        assert!(ok.is_ok());

        // Rango con 6 collarines debe fallar
        let bad = validar_registro_series(
            &tanda,
            &pasos,
            Some(TipoServicioCollarin::Mantenimiento),
            "12/2026",
            Some(1001),
            Some(1006),
        );
        assert!(bad.is_err());
    }

    #[test]
    fn tanda_sin_pqs_no_acepta_series() {
        let tanda = mock_tanda(0, 4, "recarga");
        let pasos = mock_pasos_completados(PASOS_OBLIGATORIOS_ANTES_11);

        assert!(validar_registro_series(
            &tanda,
            &pasos,
            Some(TipoServicioCollarin::Recarga),
            "12/2026",
            None,
            None
        )
        .is_ok());

        assert!(validar_registro_series(
            &tanda,
            &pasos,
            Some(TipoServicioCollarin::Recarga),
            "12/2026",
            Some(100),
            Some(103)
        )
        .is_err());
    }

    #[test]
    fn entrega_bloqueada_sin_paso_11_o_fecha_anterior() {
        let tanda = mock_tanda(3, 1, "mantenimiento");
        let solo_hasta_10 = mock_pasos_completados(PASOS_OBLIGATORIOS_ANTES_11);
        assert!(validar_entrega(&tanda, &solo_hasta_10, "15/12/2026").is_err());

        let hasta_11 = mock_pasos_completados(PASOS_OBLIGATORIOS_ANTES_12);
        // Fecha anterior a recolección (10/12/2026) debe fallar
        assert!(validar_entrega(&tanda, &hasta_11, "09/12/2026").is_err());
        // Fecha igual o posterior pasa
        assert!(validar_entrega(&tanda, &hasta_11, "19/12/2026").is_ok());
    }
}
