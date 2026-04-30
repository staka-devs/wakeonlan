use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;

use crate::{
    application::queries::{
        list_history::{ListHistoryHandler, ListHistoryQuery},
        machine_history::{MachineHistoryHandler, MachineHistoryQuery},
    },
    error::AppResult,
    interface::http::{dto::history::WakeHistoryResponse, state::AppState},
};

#[derive(Deserialize)]
pub struct PaginationQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    50
}

pub async fn list_history(
    State(state): State<AppState>,
    Query(q): Query<PaginationQuery>,
) -> AppResult<Json<Vec<WakeHistoryResponse>>> {
    let handler = ListHistoryHandler::new(state.history_repo.clone());
    let rows = handler
        .execute(ListHistoryQuery {
            limit: q.limit,
            offset: q.offset,
        })
        .await?;
    Ok(Json(
        rows.into_iter().map(WakeHistoryResponse::from).collect(),
    ))
}

pub async fn machine_history(
    State(state): State<AppState>,
    Path(machine_id): Path<i32>,
    Query(q): Query<PaginationQuery>,
) -> AppResult<Json<Vec<WakeHistoryResponse>>> {
    let handler = MachineHistoryHandler::new(state.history_repo.clone());
    let rows = handler
        .execute(MachineHistoryQuery {
            machine_id,
            limit: q.limit,
            offset: q.offset,
        })
        .await?;
    Ok(Json(
        rows.into_iter().map(WakeHistoryResponse::from).collect(),
    ))
}
