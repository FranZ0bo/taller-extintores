use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Validacion(String),

    #[error("{0}")]
    NoAutorizado(String),

    #[error("{0}")]
    Conflicto(String),

    #[error("{0}")]
    NoEncontrado(String),

    #[error("{0}")]
    ReglaNegocio(String),

    #[error("Error de base de datos: {0}")]
    BaseDatos(#[from] sqlx::Error),
}

#[derive(Serialize)]
struct ErrorBody {
    codigo: &'static str,
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, codigo, mensaje) = match self {
            AppError::Validacion(msg) => (StatusCode::BAD_REQUEST, "VALIDACION", msg),
            AppError::NoAutorizado(msg) => (StatusCode::UNAUTHORIZED, "NO_AUTORIZADO", msg),
            AppError::Conflicto(msg) => (StatusCode::CONFLICT, "CONFLICTO", msg),
            AppError::NoEncontrado(msg) => (StatusCode::NOT_FOUND, "NO_ENCONTRADO", msg),
            AppError::ReglaNegocio(msg) => (StatusCode::UNPROCESSABLE_ENTITY, "REGLA_NEGOCIO", msg),
            AppError::BaseDatos(err) => {
                tracing::error!(error = %err, "Error interno de base de datos");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "ERROR_INTERNO",
                    "Ocurrió un error interno al consultar la base de datos.".to_string(),
                )
            }
        };

        (
            status,
            Json(ErrorBody {
                codigo,
                error: mensaje,
            }),
        )
            .into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
