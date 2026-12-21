use axum::extract::{Request, State};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

const COOKIE_NAME: &str = "taller_sesion";
const SESSION_DAYS: i64 = 30;

fn comparacion_constante(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn extraer_token_cookie(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(COOKIE)?.to_str().ok()?;
    for par in raw.split(';') {
        let mut partes = par.trim().splitn(2, '=');
        let k = partes.next()?.trim();
        let v = partes.next()?.trim();
        if k == COOKIE_NAME && !v.is_empty() {
            return Some(v.to_string());
        }
    }
    None
}

fn es_peticion_https(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

pub async fn validar_sesion(state: &AppState, headers: &HeaderMap) -> AppResult<()> {
    if state.access_code.is_none() {
        return Ok(());
    }

    let token = extraer_token_cookie(headers).ok_or_else(|| {
        AppError::NoAutorizado("Acceso protegido. Ingresa la clave del taller.".to_string())
    })?;

    let ahora = Utc::now().to_rfc3339();
    let valido: Option<(String,)> = sqlx::query_as(
        "SELECT token FROM sesiones WHERE token = $1 AND expira_en > $2 LIMIT 1",
    )
    .bind(&token)
    .bind(&ahora)
    .fetch_optional(&state.db)
    .await?;

    if valido.is_none() {
        return Err(AppError::NoAutorizado(
            "Tu sesión expiró o no es válida. Ingresa nuevamente la clave del taller.".to_string(),
        ));
    }

    Ok(())
}

pub async fn require_auth(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    if let Err(err) = validar_sesion(&state, req.headers()).await {
        return err.into_response();
    }
    next.run(req).await
}

#[derive(Serialize)]
pub struct EstadoAuthResp {
    pub requiere_clave: bool,
    pub autenticado: bool,
}

pub async fn estado(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<EstadoAuthResp>> {
    let requiere_clave = state.access_code.is_some();
    let autenticado = if !requiere_clave {
        true
    } else {
        validar_sesion(&state, &headers).await.is_ok()
    };

    Ok(Json(EstadoAuthResp {
        requiere_clave,
        autenticado,
    }))
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub clave: String,
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginReq>,
) -> AppResult<Response> {
    let Some(ref expected) = state.access_code else {
        return Ok(Json(EstadoAuthResp {
            requiere_clave: false,
            autenticado: true,
        })
        .into_response());
    };

    if !comparacion_constante(req.clave.trim(), expected) {
        return Err(AppError::NoAutorizado(
            "Clave de acceso incorrecta.".to_string(),
        ));
    }

    let ahora = Utc::now();
    let expira = ahora + Duration::days(SESSION_DAYS);
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());

    // Limpieza de sesiones expiradas y guardado de la nueva sesión
    sqlx::query("DELETE FROM sesiones WHERE expira_en <= $1")
        .bind(ahora.to_rfc3339())
        .execute(&state.db)
        .await?;

    sqlx::query("INSERT INTO sesiones (token, creado_en, expira_en) VALUES ($1, $2, $3)")
        .bind(&token)
        .bind(ahora.to_rfc3339())
        .bind(expira.to_rfc3339())
        .execute(&state.db)
        .await?;

    let max_age = SESSION_DAYS * 24 * 60 * 60;
    let secure_flag = if es_peticion_https(&headers) {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "{}={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
        COOKIE_NAME, token, max_age, secure_flag
    );

    let mut resp = Json(EstadoAuthResp {
        requiere_clave: true,
        autenticado: true,
    })
    .into_response();

    if let Ok(hv) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(SET_COOKIE, hv);
    }

    Ok(resp)
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Response> {
    if let Some(token) = extraer_token_cookie(&headers) {
        sqlx::query("DELETE FROM sesiones WHERE token = $1")
            .bind(token)
            .execute(&state.db)
            .await?;
    }

    let secure_flag = if es_peticion_https(&headers) {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{}",
        COOKIE_NAME, secure_flag
    );

    let mut resp = Json(EstadoAuthResp {
        requiere_clave: state.access_code.is_some(),
        autenticado: state.access_code.is_none(),
    })
    .into_response();

    if let Ok(hv) = HeaderValue::from_str(&cookie) {
        resp.headers_mut().insert(SET_COOKIE, hv);
    }

    Ok(resp)
}
