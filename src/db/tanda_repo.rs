use chrono::Utc;
use sqlx::Sqlite;
use uuid::Uuid;

use crate::api::dto::{
    ActualizarTandaReq, ClienteSugeridoDto, CrearTandaReq, TandaDetalleDto, TandaResumenDto,
};
use crate::domain::fecha::{FechaLocal, MesAnio};
use crate::domain::flujo::PASOS_FLUJO;
use crate::domain::tanda::{EventoRow, IncidenciaRow, PasoRow, TandaRow};
use crate::domain::validaciones::{validar_cantidades, verificar_tanda_abierta};
use crate::db::DbPool;
use crate::error::{AppError, AppResult};

pub async fn crear_pasos_ciclo_tx(
    tx: &mut sqlx::Transaction<'_, Sqlite>,
    tanda_id: &str,
    ciclo: i64,
) -> Result<(), sqlx::Error> {
    for paso in PASOS_FLUJO {
        let paso_id = Uuid::new_v4().to_string();
        sqlx::query(
            r#"
            INSERT INTO tanda_pasos (
                id, tanda_id, ciclo, paso_codigo, es_subpaso, es_opcional, completado, notas
            ) VALUES ($1, $2, $3, $4, $5, $6, 0, '')
            "#,
        )
        .bind(paso_id)
        .bind(tanda_id)
        .bind(ciclo)
        .bind(paso.codigo)
        .bind(i64::from(paso.es_subpaso))
        .bind(i64::from(paso.es_opcional))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub async fn registrar_evento_tx(
    tx: &mut sqlx::Transaction<'_, Sqlite>,
    tanda_id: &str,
    tipo_evento: &str,
    resumen: &str,
    operador: Option<&str>,
    ahora: &str,
) -> Result<(), sqlx::Error> {
    let evento_id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO tanda_eventos (id, tanda_id, tipo_evento, resumen, operador, creado_en)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(evento_id)
    .bind(tanda_id)
    .bind(tipo_evento)
    .bind(resumen)
    .bind(operador)
    .bind(ahora)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn crear_tanda(
    pool: &DbPool,
    req: CrearTandaReq,
    operador: Option<&str>,
) -> AppResult<TandaResumenDto> {
    let folio = req.folio.trim().to_string();
    if folio.is_empty() {
        return Err(AppError::Validacion(
            "El folio de orden es obligatorio.".to_string(),
        ));
    }

    let cliente_nombre = req.cliente_nombre.trim().to_string();
    if cliente_nombre.is_empty() {
        return Err(AppError::Validacion(
            "El nombre del cliente o condominio es obligatorio.".to_string(),
        ));
    }

    let cliente_ubicacion = req.cliente_ubicacion.trim().to_string();
    let observaciones = req.observaciones_capacidades.trim().to_string();

    let fecha_recoleccion = FechaLocal::parse_dd_mm_aaaa(&req.fecha_recoleccion)?;
    let _total = validar_cantidades(
        req.cantidad_pqs,
        req.cantidad_co2,
        req.cantidad_h2o,
        req.cantidad_agentes_limpios,
        req.extintores_rentados,
        req.pruebas_hidrostaticas,
    )?;

    let mes_anio = match req.mes_anio_servicio {
        Some(ref s) if !s.trim().is_empty() => MesAnio::parse_mm_aaaa(s)?.to_mm_aaaa(),
        _ => MesAnio::actual().to_mm_aaaa(),
    };

    let existente: Option<(String,)> =
        sqlx::query_as("SELECT id FROM tandas WHERE folio = $1 LIMIT 1")
            .bind(&folio)
            .fetch_optional(pool)
            .await?;

    if existente.is_some() {
        return Err(AppError::Conflicto(format!(
            "Ya existe una tanda registrada con el folio '{}'.",
            folio
        )));
    }

    let id = Uuid::new_v4().to_string();
    let ahora = Utc::now().to_rfc3339();

    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO tandas (
            id, folio, cliente_nombre, cliente_ubicacion, tipo_servicio,
            fecha_recoleccion, fecha_entrega,
            cantidad_pqs, cantidad_co2, cantidad_h2o, cantidad_agentes_limpios,
            observaciones_capacidades, extintores_rentados, pruebas_hidrostaticas,
            tipo_servicio_collarin, mes_anio_servicio, serie_inicio, serie_fin,
            estado, ciclo_actual, creado_en, actualizado_en
        ) VALUES (
            $1, $2, $3, $4, $5,
            $6, NULL,
            $7, $8, $9, $10,
            $11, $12, $13,
            NULL, $14, NULL, NULL,
            'en_proceso', 1, $15, $15
        )
        "#,
    )
    .bind(&id)
    .bind(&folio)
    .bind(&cliente_nombre)
    .bind(&cliente_ubicacion)
    .bind(req.tipo_servicio.as_str())
    .bind(fecha_recoleccion.to_iso())
    .bind(req.cantidad_pqs)
    .bind(req.cantidad_co2)
    .bind(req.cantidad_h2o)
    .bind(req.cantidad_agentes_limpios)
    .bind(&observaciones)
    .bind(req.extintores_rentados)
    .bind(req.pruebas_hidrostaticas)
    .bind(&mes_anio)
    .bind(&ahora)
    .execute(&mut *tx)
    .await?;

    crear_pasos_ciclo_tx(&mut tx, &id, 1).await?;

    let resumen_ev = format!(
        "Tanda folio {} creada para {} ({} extintores).",
        folio,
        cliente_nombre,
        req.cantidad_pqs + req.cantidad_co2 + req.cantidad_h2o + req.cantidad_agentes_limpios
    );
    registrar_evento_tx(&mut tx, &id, "creada", &resumen_ev, operador, &ahora).await?;

    tx.commit().await?;

    obtener_resumen(pool, &id).await
}

pub async fn listar_tandas(
    pool: &DbPool,
    estado: Option<&str>,
    busqueda: Option<&str>,
) -> AppResult<Vec<TandaResumenDto>> {
    let estado_filtro = match estado {
        Some("en_proceso") => Some("en_proceso"),
        Some("finalizada") => Some("finalizada"),
        Some("todas") | None | Some("") => None,
        Some(otro) => {
            return Err(AppError::Validacion(format!(
                "Filtro de estado inválido: '{}'. Usa en_proceso, finalizada o todas.",
                otro
            )));
        }
    };

    let q_like = busqueda
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let rows: Vec<TandaRow> = sqlx::query_as(
        r#"
        SELECT *
        FROM tandas
        WHERE ($1 IS NULL OR estado = $1)
          AND (
              $2 IS NULL
              OR LOWER(folio) LIKE $2
              OR LOWER(cliente_nombre) LIKE $2
              OR LOWER(cliente_ubicacion) LIKE $2
          )
        ORDER BY
            CASE WHEN estado = 'en_proceso' THEN 0 ELSE 1 END,
            actualizado_en DESC
        "#,
    )
    .bind(estado_filtro)
    .bind(q_like)
    .fetch_all(pool)
    .await?;

    let mut resultado = Vec::with_capacity(rows.len());
    for row in rows {
        let (pasos_completados, total_fugas) = contar_progreso_y_fugas(pool, &row.id, row.ciclo_actual).await?;
        resultado.push(TandaResumenDto::desde_row(&row, pasos_completados, total_fugas)?);
    }

    Ok(resultado)
}

pub async fn obtener_resumen(pool: &DbPool, id: &str) -> AppResult<TandaResumenDto> {
    let row = obtener_tanda_row(pool, id).await?;
    let (pasos_completados, total_fugas) = contar_progreso_y_fugas(pool, &row.id, row.ciclo_actual).await?;
    TandaResumenDto::desde_row(&row, pasos_completados, total_fugas)
}

pub async fn obtener_detalle(pool: &DbPool, id: &str) -> AppResult<TandaDetalleDto> {
    let row = obtener_tanda_row(pool, id).await?;

    let pasos: Vec<PasoRow> = sqlx::query_as(
        "SELECT * FROM tanda_pasos WHERE tanda_id = $1 ORDER BY ciclo DESC, paso_codigo ASC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;

    let incidencias: Vec<IncidenciaRow> = sqlx::query_as(
        "SELECT * FROM tanda_incidencias WHERE tanda_id = $1 ORDER BY creado_en DESC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;

    let eventos: Vec<EventoRow> = sqlx::query_as(
        "SELECT * FROM tanda_eventos WHERE tanda_id = $1 ORDER BY creado_en DESC LIMIT 60",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;

    TandaDetalleDto::construir(&row, pasos, incidencias, eventos)
}

pub async fn actualizar_tanda(
    pool: &DbPool,
    id: &str,
    req: ActualizarTandaReq,
    operador: Option<&str>,
) -> AppResult<TandaResumenDto> {
    let actual = obtener_tanda_row(pool, id).await?;
    verificar_tanda_abierta(&actual)?;

    let cliente_nombre = req
        .cliente_nombre
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.cliente_nombre.clone());
    if cliente_nombre.is_empty() {
        return Err(AppError::Validacion(
            "El nombre del cliente no puede quedar vacío.".to_string(),
        ));
    }

    let cliente_ubicacion = req
        .cliente_ubicacion
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.cliente_ubicacion.clone());
    let observaciones = req
        .observaciones_capacidades
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| actual.observaciones_capacidades.clone());
    let rentados = req.extintores_rentados.unwrap_or(actual.extintores_rentados);
    let pruebas = req.pruebas_hidrostaticas.unwrap_or(actual.pruebas_hidrostaticas);

    validar_cantidades(
        actual.cantidad_pqs,
        actual.cantidad_co2,
        actual.cantidad_h2o,
        actual.cantidad_agentes_limpios,
        rentados,
        pruebas,
    )?;

    let mes_anio = match req.mes_anio_servicio {
        Some(ref s) if !s.trim().is_empty() => Some(MesAnio::parse_mm_aaaa(s)?.to_mm_aaaa()),
        _ => actual.mes_anio_servicio.clone(),
    };

    let ahora = Utc::now().to_rfc3339();
    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE tandas
        SET cliente_nombre = $1,
            cliente_ubicacion = $2,
            observaciones_capacidades = $3,
            extintores_rentados = $4,
            pruebas_hidrostaticas = $5,
            mes_anio_servicio = $6,
            actualizado_en = $7
        WHERE id = $8
        "#,
    )
    .bind(&cliente_nombre)
    .bind(&cliente_ubicacion)
    .bind(&observaciones)
    .bind(rentados)
    .bind(pruebas)
    .bind(&mes_anio)
    .bind(&ahora)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    registrar_evento_tx(
        &mut tx,
        id,
        "actualizada",
        "Datos logísticos u observaciones actualizados.",
        operador,
        &ahora,
    )
    .await?;

    tx.commit().await?;

    obtener_resumen(pool, id).await
}

pub async fn obtener_tanda_row(pool: &DbPool, id: &str) -> AppResult<TandaRow> {
    sqlx::query_as("SELECT * FROM tandas WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NoEncontrado(format!("No se encontró la tanda con id '{}'.", id)))
}

pub async fn contar_progreso_y_fugas(
    pool: &DbPool,
    tanda_id: &str,
    ciclo_actual: i64,
) -> Result<(i64, i64), sqlx::Error> {
    let (pasos_completados,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM tanda_pasos
        WHERE tanda_id = $1 AND ciclo = $2 AND es_subpaso = 0 AND completado = 1
        "#,
    )
    .bind(tanda_id)
    .bind(ciclo_actual)
    .fetch_one(pool)
    .await?;

    let (total_fugas,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tanda_incidencias WHERE tanda_id = $1 AND tipo = 'fuga'",
    )
    .bind(tanda_id)
    .fetch_one(pool)
    .await?;

    Ok((pasos_completados, total_fugas))
}

pub async fn sugerir_clientes(
    pool: &DbPool,
    q: Option<&str>,
) -> AppResult<Vec<ClienteSugeridoDto>> {
    let filtro = q
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_lowercase()));

    let rows: Vec<ClienteSugeridoDto> = sqlx::query_as(
        r#"
        SELECT
            cliente_nombre,
            cliente_ubicacion,
            COUNT(*) AS total_tandas
        FROM tandas
        WHERE $1 IS NULL
           OR LOWER(cliente_nombre) LIKE $1
           OR LOWER(cliente_ubicacion) LIKE $1
        GROUP BY cliente_nombre, cliente_ubicacion
        ORDER BY total_tandas DESC, cliente_nombre ASC
        LIMIT 25
        "#,
    )
    .bind(filtro)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
