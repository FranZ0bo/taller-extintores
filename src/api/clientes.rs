use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use crate::api::dto::ClienteSugeridoDto;
use crate::db::tanda_repo;
use crate::error::AppResult;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ClientesQuery {
    pub q: Option<String>,
}

pub async fn sugerir(
    State(state): State<AppState>,
    Query(query): Query<ClientesQuery>,
) -> AppResult<Json<Vec<ClienteSugeridoDto>>> {
    let clientes = tanda_repo::sugerir_clientes(&state.db, query.q.as_deref()).await?;
    Ok(Json(clientes))
}
