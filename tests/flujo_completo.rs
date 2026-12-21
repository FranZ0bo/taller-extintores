use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use taller_extintores::api::construir_router;
use taller_extintores::db::conectar_y_migrar;
use taller_extintores::state::AppState;

async fn setup_app() -> (axum::Router, AppState) {
    let db = conectar_y_migrar("sqlite::memory:")
        .await
        .expect("db memoria");
    let state = AppState::nuevo(db);
    let router = construir_router(state.clone(), None);
    (router, state)
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-operador", "TecnicoPrueba");

    let req = match body {
        Some(v) => builder
            .body(Body::from(v.to_string()))
            .expect("request con body"),
        None => builder.body(Body::empty()).expect("request vacio"),
    };

    let resp = app.clone().oneshot(req).await.expect("response");
    let status = resp.status();
    let bytes = resp.into_body().collect().await.expect("bytes").to_bytes();
    let parsed: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("json valido")
    };
    (status, parsed)
}

#[tokio::test]
async fn flujo_completo_con_fuga_collarines_y_entrega() {
    let (app, state) = setup_app().await;
    let mut ws_rx = state.ws_tx.subscribe();

    // 1. Fecha inválida rechazada
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0145",
            "cliente_nombre": "Condominio Las Palmas",
            "cliente_ubicacion": "Torre A",
            "tipo_servicio": "mantenimiento",
            "fecha_recoleccion": "2026-12-10",
            "cantidad_pqs": 4,
            "cantidad_co2": 2,
            "cantidad_h2o": 1
        })),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    // 2. Creación válida: 4 PQS + 2 CO2 + 1 H2O = 7 total, 4 collarines requeridos
    let (st, creada) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0145",
            "cliente_nombre": "Condominio Las Palmas",
            "cliente_ubicacion": "Torre A",
            "tipo_servicio": "mantenimiento",
            "fecha_recoleccion": "10/12/2026",
            "cantidad_pqs": 4,
            "cantidad_co2": 2,
            "cantidad_h2o": 1,
            "observaciones_capacidades": "4 PQS de 6kg, 2 CO2 de 10lb, 1 H2O de 9L",
            "extintores_rentados": 2,
            "pruebas_hidrostaticas": 1,
            "mes_anio_servicio": "12/2026"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(creada["folio"], "0145");
    assert_eq!(creada["total_extintores"], 7);
    assert_eq!(creada["collarines_requeridos"], 4);
    assert!(creada["fecha_entrega"].is_null());
    let tanda_id = creada["id"].as_str().unwrap().to_string();

    // Verifica evento WS de creación
    let ev = ws_rx.try_recv().expect("evento ws tanda_creada");
    let ev_json = serde_json::to_value(&ev).unwrap();
    assert_eq!(ev_json["type"], "tanda_creada");

    // 3. Folio duplicado rechazado con 409
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0145",
            "cliente_nombre": "Otro",
            "tipo_servicio": "mantenimiento",
            "fecha_recoleccion": "10/12/2026",
            "cantidad_pqs": 1
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // 4. Avanzar pasos 1..6 + subpaso 2.1 + 4.1 en Ciclo 1
    for codigo in ["1", "2", "2.1", "3", "4", "4.1", "5", "6"] {
        let (st, det) = send_json(
            &app,
            Method::PATCH,
            &format!("/api/tandas/{}/pasos/{}", tanda_id, codigo),
            Some(json!({ "completado": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "fallo paso {}", codigo);
        if codigo == "4" {
            let paso4 = det["checklist_actual"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["codigo"] == "4")
                .unwrap();
            let rec = paso4["recordatorio_dinamico"].as_str().unwrap();
            assert!(rec.contains("4 extintores de PQS"));
            assert!(rec.contains("12/2026"));
            assert!(rec.contains("omitir en CO2"));
        }
    }

    // 5. Reportar fuga en Paso 6.1 reiniciando desde Paso 1 sin perder historial
    let (st, tras_fuga) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/fugas", tanda_id),
        Some(json!({
            "descripcion": "2 tanques con fuga en cuello de válvula",
            "equipos_afectados": 2,
            "reiniciar_desde_paso_1": true
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(tras_fuga["tanda"]["ciclo_actual"], 2);
    assert_eq!(tras_fuga["tanda"]["pasos_completados"], 0);
    assert_eq!(tras_fuga["historial_ciclos"].as_array().unwrap().len(), 1);
    assert_eq!(tras_fuga["incidencias"].as_array().unwrap().len(), 1);

    // 6. Intentar registrar series antes de terminar pasos 1..10 en ciclo 2 -> 422
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", tanda_id),
        Some(json!({
            "tipo_servicio_collarin": "mantenimiento",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 5001,
            "serie_fin": 5004
        })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // 7. Completar pasos 1..10 y 4.1 del Ciclo 2 (sin marcar 2.1 porque es opcional)
    for codigo in ["1", "2", "3", "4", "4.1", "5", "6", "7", "8", "9", "10"] {
        let (st, _) = send_json(
            &app,
            Method::PATCH,
            &format!("/api/tandas/{}/pasos/{}", tanda_id, codigo),
            Some(json!({ "completado": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
    }

    // 8. Intentar entregar antes del paso 11 -> 422
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/entregar", tanda_id),
        Some(json!({ "fecha_entrega": "19/12/2026" })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // 9. Paso 11 con rango incorrecto (7 en vez de 4 PQS) -> 422
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", tanda_id),
        Some(json!({
            "tipo_servicio_collarin": "recarga",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 5001,
            "serie_fin": 5007
        })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // 10. Paso 11 con rango exacto de 4 collarines (5001..=5004) -> 200
    let (st, con_series) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", tanda_id),
        Some(json!({
            "tipo_servicio_collarin": "recarga",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 5001,
            "serie_fin": 5004
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(con_series["tanda"]["serie_inicio"], 5001);
    assert_eq!(con_series["tanda"]["serie_fin"], 5004);
    assert_eq!(con_series["tanda"]["tipo_servicio_collarin"], "recarga");
    assert_eq!(con_series["tanda"]["pasos_completados"], 11);
    assert_eq!(con_series["puede_entregar"], true);

    // Verificar sugerencia de siguiente serie -> 5005
    let (st, sug) = send_json(&app, Method::GET, "/api/series/siguiente", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sug["siguiente_serie_sugerida"], 5005);

    // 11. Paso 12 con fecha anterior a recolección -> 422
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/entregar", tanda_id),
        Some(json!({ "fecha_entrega": "09/12/2026" })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // 12. Paso 12 válido -> finalizada y archivada
    let (st, finalizada) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/entregar", tanda_id),
        Some(json!({ "fecha_entrega": "19/12/2026" })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(finalizada["tanda"]["estado"], "finalizada");
    assert_eq!(finalizada["tanda"]["fecha_entrega"], "19/12/2026");
    assert_eq!(finalizada["tanda"]["pasos_completados"], 12);

    // No se puede volver a modificar una tanda archivada
    let (st, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/tandas/{}/pasos/1", tanda_id),
        Some(json!({ "completado": false })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn tanda_solo_co2_h2o_y_bloqueo_traslape_series() {
    let (app, _state) = setup_app().await;

    // Tanda A: solo CO2 y H2O (0 collarines)
    let (st, ta) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0200",
            "cliente_nombre": "Plaza Central",
            "tipo_servicio": "mantenimiento",
            "fecha_recoleccion": "15/12/2026",
            "cantidad_pqs": 0,
            "cantidad_co2": 3,
            "cantidad_h2o": 2
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(ta["collarines_requeridos"], 0);
    let ta_id = ta["id"].as_str().unwrap();

    for codigo in ["1", "2", "3", "4", "4.1", "5", "6", "7", "8", "9", "10"] {
        let (st, _) = send_json(
            &app,
            Method::PATCH,
            &format!("/api/tandas/{}/pasos/{}", ta_id, codigo),
            Some(json!({ "completado": true })),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
    }

    // Rechaza si intentan poner series a una tanda sin PQS
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", ta_id),
        Some(json!({
            "tipo_servicio_collarin": "mantenimiento",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 100,
            "serie_fin": 104
        })),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // Acepta sin series
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", ta_id),
        Some(json!({
            "tipo_servicio_collarin": "mantenimiento",
            "mes_anio_servicio": "12/2026"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Tanda B y C: validar bloqueo de traslape de series
    let (_, tb) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0201",
            "cliente_nombre": "Edificio Sol",
            "tipo_servicio": "mantenimiento",
            "fecha_recoleccion": "15/12/2026",
            "cantidad_pqs": 3
        })),
    )
    .await;
    let tb_id = tb["id"].as_str().unwrap();

    let (_, tc) = send_json(
        &app,
        Method::POST,
        "/api/tandas",
        Some(json!({
            "folio": "0202",
            "cliente_nombre": "Edificio Luna",
            "tipo_servicio": "recarga",
            "fecha_recoleccion": "15/12/2026",
            "cantidad_pqs": 3
        })),
    )
    .await;
    let tc_id = tc["id"].as_str().unwrap();

    for id in [tb_id, tc_id] {
        for codigo in ["1", "2", "3", "4", "4.1", "5", "6", "7", "8", "9", "10"] {
            send_json(
                &app,
                Method::PATCH,
                &format!("/api/tandas/{}/pasos/{}", id, codigo),
                Some(json!({ "completado": true })),
            )
            .await;
        }
    }

    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", tb_id),
        Some(json!({
            "tipo_servicio_collarin": "mantenimiento",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 1000,
            "serie_fin": 1002
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Traslape 1002..=1004 con 1000..=1002 debe devolver 409 Conflict
    let (st, err) = send_json(
        &app,
        Method::POST,
        &format!("/api/tandas/{}/registrar-series", tc_id),
        Some(json!({
            "tipo_servicio_collarin": "recarga",
            "mes_anio_servicio": "12/2026",
            "serie_inicio": 1002,
            "serie_fin": 1004
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert!(err["error"].as_str().unwrap().contains("0201"));
}

#[tokio::test]
async fn proteccion_por_clave_de_acceso_y_sesiones() {
    let db = conectar_y_migrar("sqlite::memory:")
        .await
        .expect("db memoria");
    let state = AppState::con_clave(db, Some("taller-seguro-2026".to_string()));
    let app = construir_router(state, None);

    // 1. Health y auth/estado siguen accesibles sin sesión
    let (st, auth_est) = send_json(&app, Method::GET, "/api/auth/estado", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(auth_est["requiere_clave"], true);
    assert_eq!(auth_est["autenticado"], false);

    // 2. Endpoint protegido devuelve 401 sin cookie
    let (st, _) = send_json(&app, Method::GET, "/api/tandas", None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // 3. Clave incorrecta devuelve 401
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        Some(json!({ "clave": "incorrecta" })),
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // 4. Clave correcta devuelve 200 y Set-Cookie
    let login_req = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/login")
        .header("content-type", "application/json")
        .body(Body::from(json!({ "clave": "taller-seguro-2026" }).to_string()))
        .unwrap();
    let login_resp = app.clone().oneshot(login_req).await.unwrap();
    assert_eq!(login_resp.status(), StatusCode::OK);
    let set_cookie = login_resp
        .headers()
        .get("set-cookie")
        .expect("debe emitir cookie")
        .to_str()
        .unwrap()
        .to_string();
    let cookie_pair = set_cookie.split(';').next().unwrap().to_string();
    assert!(cookie_pair.starts_with("taller_sesion="));

    // 5. Con cookie válida permite consultar /api/tandas
    let list_req = Request::builder()
        .method(Method::GET)
        .uri("/api/tandas")
        .header("cookie", &cookie_pair)
        .body(Body::empty())
        .unwrap();
    let list_resp = app.clone().oneshot(list_req).await.unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);

    // 6. Logout revoca sesión en DB
    let logout_req = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/logout")
        .header("cookie", &cookie_pair)
        .body(Body::empty())
        .unwrap();
    let logout_resp = app.clone().oneshot(logout_req).await.unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);

    let after_req = Request::builder()
        .method(Method::GET)
        .uri("/api/tandas")
        .header("cookie", &cookie_pair)
        .body(Body::empty())
        .unwrap();
    let after_resp = app.clone().oneshot(after_req).await.unwrap();
    assert_eq!(after_resp.status(), StatusCode::UNAUTHORIZED);
}
