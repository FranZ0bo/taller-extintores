use chrono::Utc;
use uuid::Uuid;

use crate::api::dto::{
    EntregarTandaReq, IncidenciaDto, RegistrarSeriesReq, ReportarFugaReq, TandaDetalleDto,
    TogglePasoReq,
};
use crate::db::tanda_repo::{
    crear_pasos_ciclo_tx, obtener_detalle, obtener_tanda_row, registrar_evento_tx,
};
use crate::db::DbPool;
use crate::domain::flujo::{buscar_definicion, es_paso_toggle_libre};
use crate::domain::tanda::{IncidenciaRow, PasoRow};
use crate::domain::validaciones::{
    validar_entrega, validar_registro_series, verificar_tanda_abierta,
};
use crate::error::{AppError, AppResult};

pub async fn toggle_paso(
    pool: &DbPool,
    tanda_id: &str,
    codigo: &str,
    req: TogglePasoReq,
    operador: Option<&str>,
) -> AppResult<TandaDetalleDto> {
    if !es_paso_toggle_libre(codigo) {
        return Err(AppError::ReglaNegocio(match codigo {
            "11" => "El paso 11 debe completarse desde el registro de series de collarines (/registrar-series).".to_string(),
            "12" => "El paso 12 debe completarse desde el registro de entrega (/entregar).".to_string(),
            _ => format!("El código de paso '{}' no es válido en el flujo de 12 pasos.", codigo),
        }));
    }

    let tanda = obtener_tanda_row(pool, tanda_id).await?;
    verificar_tanda_abierta(&tanda)?;

    let ahora = Utc::now().to_rfc3339();
    let completado_val = i64::from(req.completado);
    let completado_en = if req.completado {
        Some(ahora.as_str())
    } else {
        None
    };
    let completado_por = if req.completado { operador } else { None };
    let notas = req.notas.map(|n| n.trim().to_string());

    let mut tx = pool.begin().await?;

    let updated = if let Some(ref n) = notas {
        sqlx::query(
            r#"
            UPDATE tanda_pasos
            SET completado = $1,
                completado_por = $2,
                completado_en = $3,
                notas = $4
            WHERE tanda_id = $5 AND ciclo = $6 AND paso_codigo = $7
            "#,
        )
        .bind(completado_val)
        .bind(completado_por)
        .bind(completado_en)
        .bind(n)
        .bind(tanda_id)
        .bind(tanda.ciclo_actual)
        .bind(codigo)
        .execute(&mut *tx)
        .await?
    } else {
        sqlx::query(
            r#"
            UPDATE tanda_pasos
            SET completado = $1,
                completado_por = $2,
                completado_en = $3
            WHERE tanda_id = $4 AND ciclo = $5 AND paso_codigo = $6
            "#,
        )
        .bind(completado_val)
        .bind(completado_por)
        .bind(completado_en)
        .bind(tanda_id)
        .bind(tanda.ciclo_actual)
        .bind(codigo)
        .execute(&mut *tx)
        .await?
    };

    if updated.rows_affected() == 0 {
        return Err(AppError::NoEncontrado(format!(
            "No se encontró el paso '{}' en el ciclo {}.",
            codigo, tanda.ciclo_actual
        )));
    }

    sqlx::query("UPDATE tandas SET actualizado_en = $1 WHERE id = $2")
        .bind(&ahora)
        .bind(tanda_id)
        .execute(&mut *tx)
        .await?;

    let titulo = buscar_definicion(codigo)
        .map(|d| d.titulo)
        .unwrap_or(codigo);
    let verbo = if req.completado {
        "completó"
    } else {
        "desmarcó"
    };
    let resumen = format!("Ciclo {}: se {} el paso {} ({}).", tanda.ciclo_actual, verbo, codigo, titulo);
    registrar_evento_tx(&mut tx, tanda_id, "paso_actualizado", &resumen, operador, &ahora).await?;

    tx.commit().await?;

    obtener_detalle(pool, tanda_id).await
}

pub async fn reportar_fuga(
    pool: &DbPool,
    tanda_id: &str,
    req: ReportarFugaReq,
    operador: Option<&str>,
) -> AppResult<(TandaDetalleDto, IncidenciaDto)> {
    let descripcion = req.descripcion.trim().to_string();
    if descripcion.is_empty() {
        return Err(AppError::Validacion(
            "Debes describir la incidencia de fuga (por ejemplo: '2 tanques con fuga en válvula')."
                .to_string(),
        ));
    }

    let tanda = obtener_tanda_row(pool, tanda_id).await?;
    verificar_tanda_abierta(&tanda)?;

    if let Some(afectados) = req.equipos_afectados {
        if afectados <= 0 {
            return Err(AppError::Validacion(
                "La cantidad de equipos con fuga debe ser mayor a 0.".to_string(),
            ));
        }
        if afectados > tanda.total_extintores() {
            return Err(AppError::Validacion(format!(
                "Los equipos con fuga ({}) no pueden superar el total de la tanda ({}).",
                afectados,
                tanda.total_extintores()
            )));
        }
    }

    let ahora = Utc::now().to_rfc3339();
    let incidencia_id = Uuid::new_v4().to_string();
    let nuevo_ciclo = if req.reiniciar_desde_paso_1 {
        Some(tanda.ciclo_actual + 1)
    } else {
        None
    };

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO tanda_incidencias (
            id, tanda_id, ciclo_origen, paso_codigo, tipo, descripcion,
            equipos_afectados, reinicio_flujo, nuevo_ciclo, reportado_por, creado_en
        ) VALUES ($1, $2, $3, '6', 'fuga', $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(&incidencia_id)
    .bind(tanda_id)
    .bind(tanda.ciclo_actual)
    .bind(&descripcion)
    .bind(req.equipos_afectados)
    .bind(i64::from(req.reiniciar_desde_paso_1))
    .bind(nuevo_ciclo)
    .bind(operador)
    .bind(&ahora)
    .execute(&mut *tx)
    .await?;

    if let Some(ciclo_nuevo) = nuevo_ciclo {
        sqlx::query(
            r#"
            UPDATE tandas
            SET ciclo_actual = $1,
                actualizado_en = $2
            WHERE id = $3
            "#,
        )
        .bind(ciclo_nuevo)
        .bind(&ahora)
        .bind(tanda_id)
        .execute(&mut *tx)
        .await?;

        crear_pasos_ciclo_tx(&mut tx, tanda_id, ciclo_nuevo).await?;

        let resumen = format!(
            "Fuga reportada en ciclo {} ({}). Se abrió ciclo de retrabajo #{} desde el Paso 1.",
            tanda.ciclo_actual, descripcion, ciclo_nuevo
        );
        registrar_evento_tx(&mut tx, tanda_id, "retrabajo", &resumen, operador, &ahora).await?;
    } else {
        sqlx::query("UPDATE tandas SET actualizado_en = $1 WHERE id = $2")
            .bind(&ahora)
            .bind(tanda_id)
            .execute(&mut *tx)
            .await?;

        let resumen = format!(
            "Fuga reportada en ciclo {} ({}) sin reiniciar flujo.",
            tanda.ciclo_actual, descripcion
        );
        registrar_evento_tx(&mut tx, tanda_id, "fuga_reportada", &resumen, operador, &ahora)
            .await?;
    }

    let inc_row: IncidenciaRow =
        sqlx::query_as("SELECT * FROM tanda_incidencias WHERE id = $1")
            .bind(&incidencia_id)
            .fetch_one(&mut *tx)
            .await?;

    tx.commit().await?;

    let detalle = obtener_detalle(pool, tanda_id).await?;
    Ok((detalle, IncidenciaDto::from(inc_row)))
}

pub async fn registrar_series(
    pool: &DbPool,
    tanda_id: &str,
    req: RegistrarSeriesReq,
    operador: Option<&str>,
) -> AppResult<TandaDetalleDto> {
    let tanda = obtener_tanda_row(pool, tanda_id).await?;
    let pasos_ciclo: Vec<PasoRow> = sqlx::query_as(
        "SELECT * FROM tanda_pasos WHERE tanda_id = $1 AND ciclo = $2",
    )
    .bind(tanda_id)
    .bind(tanda.ciclo_actual)
    .fetch_all(pool)
    .await?;

    let validado = validar_registro_series(
        &tanda,
        &pasos_ciclo,
        req.tipo_servicio_collarin,
        &req.mes_anio_servicio,
        req.serie_inicio,
        req.serie_fin,
    )?;

    // Verificar que el rango de series no se traslape con otra tanda
    if let (Some(inicio), Some(fin)) = (validado.serie_inicio, validado.serie_fin) {
        let conflicto: Option<(String, i64, i64)> = sqlx::query_as(
            r#"
            SELECT folio, serie_inicio, serie_fin
            FROM tandas
            WHERE id != $1
              AND serie_inicio IS NOT NULL
              AND serie_fin IS NOT NULL
              AND serie_inicio <= $2
              AND serie_fin >= $3
            LIMIT 1
            "#,
        )
        .bind(tanda_id)
        .bind(fin)
        .bind(inicio)
        .fetch_optional(pool)
        .await?;

        if let Some((folio_conf, s_ini, s_fin)) = conflicto {
            return Err(AppError::Conflicto(format!(
                "El rango de series {}-{} se traslapa con la tanda folio '{}' (series {}-{}).",
                inicio, fin, folio_conf, s_ini, s_fin
            )));
        }
    }

    let ahora = Utc::now().to_rfc3339();
    let servicio_str = validado.tipo_servicio_collarin.map(|s| s.as_str());

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE tandas
        SET tipo_servicio_collarin = $1,
            mes_anio_servicio = $2,
            serie_inicio = $3,
            serie_fin = $4,
            actualizado_en = $5
        WHERE id = $6
        "#,
    )
    .bind(servicio_str)
    .bind(&validado.mes_anio_servicio)
    .bind(validado.serie_inicio)
    .bind(validado.serie_fin)
    .bind(&ahora)
    .bind(tanda_id)
    .execute(&mut *tx)
    .await?;

    let nota_paso_11 = match (validado.serie_inicio, validado.serie_fin, validado.tipo_servicio_collarin) {
        (Some(i), Some(f), Some(serv)) => format!(
            "{} ({}) | Series {}-{}",
            serv.etiqueta(),
            validado.mes_anio_servicio,
            i,
            f
        ),
        _ => format!(
            "Sin collarines (0 PQS elegibles) | {}",
            validado.mes_anio_servicio
        ),
    };

    sqlx::query(
        r#"
        UPDATE tanda_pasos
        SET completado = 1,
            completado_por = $1,
            completado_en = $2,
            notas = $3
        WHERE tanda_id = $4 AND ciclo = $5 AND paso_codigo = '11'
        "#,
    )
    .bind(operador)
    .bind(&ahora)
    .bind(&nota_paso_11)
    .bind(tanda_id)
    .bind(tanda.ciclo_actual)
    .execute(&mut *tx)
    .await?;

    registrar_evento_tx(
        &mut tx,
        tanda_id,
        "series_registradas",
        &format!("Paso 11 registrado: {}.", nota_paso_11),
        operador,
        &ahora,
    )
    .await?;

    tx.commit().await?;

    obtener_detalle(pool, tanda_id).await
}

pub async fn entregar_tanda(
    pool: &DbPool,
    tanda_id: &str,
    req: EntregarTandaReq,
    operador: Option<&str>,
) -> AppResult<TandaDetalleDto> {
    let tanda = obtener_tanda_row(pool, tanda_id).await?;
    let pasos_ciclo: Vec<PasoRow> = sqlx::query_as(
        "SELECT * FROM tanda_pasos WHERE tanda_id = $1 AND ciclo = $2",
    )
    .bind(tanda_id)
    .bind(tanda.ciclo_actual)
    .fetch_all(pool)
    .await?;

    let fecha_entrega = validar_entrega(&tanda, &pasos_ciclo, &req.fecha_entrega)?;
    let ahora = Utc::now().to_rfc3339();

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE tandas
        SET fecha_entrega = $1,
            estado = 'finalizada',
            actualizado_en = $2
        WHERE id = $3
        "#,
    )
    .bind(fecha_entrega.to_iso())
    .bind(&ahora)
    .bind(tanda_id)
    .execute(&mut *tx)
    .await?;

    let nota_entrega = format!("Entregada el {}", fecha_entrega.to_dd_mm_aaaa());
    sqlx::query(
        r#"
        UPDATE tanda_pasos
        SET completado = 1,
            completado_por = $1,
            completado_en = $2,
            notas = $3
        WHERE tanda_id = $4 AND ciclo = $5 AND paso_codigo = '12'
        "#,
    )
    .bind(operador)
    .bind(&ahora)
    .bind(&nota_entrega)
    .bind(tanda_id)
    .bind(tanda.ciclo_actual)
    .execute(&mut *tx)
    .await?;

    registrar_evento_tx(
        &mut tx,
        tanda_id,
        "entregada",
        &format!(
            "Tanda folio {} entregada a {} el {} y archivada.",
            tanda.folio,
            tanda.cliente_nombre,
            fecha_entrega.to_dd_mm_aaaa()
        ),
        operador,
        &ahora,
    )
    .await?;

    tx.commit().await?;

    obtener_detalle(pool, tanda_id).await
}

pub async fn siguiente_serie_sugerida(pool: &DbPool) -> AppResult<i64> {
    let (siguiente,): (i64,) = sqlx::query_as(
        "SELECT COALESCE(MAX(serie_fin), 0) + 1 FROM tandas WHERE serie_fin IS NOT NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(siguiente)
}
