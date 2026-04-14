use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    application::{
        commands::{
            create_machine::CreateMachineHandler,
            delete_machine::{DeleteMachineCommand, DeleteMachineHandler},
            update_machine::UpdateMachineHandler,
            wake_machine::{WakeMachineCommand, WakeMachineHandler},
        },
        queries::{
            get_machine::{GetMachineHandler, GetMachineQuery},
            list_machines::{ListMachinesHandler, ListMachinesQuery},
            machine_status::{GetMachineStatusHandler, GetMachineStatusQuery},
        },
    },
    error::{AppError, AppResult},
    interface::http::{
        dto::machine::{
            CreateMachineRequest, MachineResponse, StatusResponse, UpdateMachineRequest,
            WakeResponse,
        },
        state::AppState,
    },
};

// ─── Query Handlers ───────────────────────────────────────────────────────────

pub async fn list_machines(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<MachineResponse>>> {
    let handler = ListMachinesHandler::new(state.machine_repo.clone());
    let machines = handler.execute(ListMachinesQuery).await?;
    Ok(Json(machines.into_iter().map(MachineResponse::from).collect()))
}

pub async fn get_machine(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<MachineResponse>> {
    let handler = GetMachineHandler::new(state.machine_repo.clone());
    let machine = handler
        .execute(GetMachineQuery { id })
        .await?
        .ok_or(AppError::Domain(crate::domain::error::DomainError::NotFound))?;
    Ok(Json(MachineResponse::from(machine)))
}

pub async fn machine_status(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<StatusResponse>> {
    let handler =
        GetMachineStatusHandler::new(state.machine_repo.clone(), state.status_svc.clone());
    let result = handler
        .execute(GetMachineStatusQuery { machine_id: id })
        .await?;
    Ok(Json(StatusResponse {
        online: result.online,
        method: result.method,
    }))
}

// ─── Command Handlers ─────────────────────────────────────────────────────────

pub async fn create_machine(
    State(state): State<AppState>,
    Json(req): Json<CreateMachineRequest>,
) -> AppResult<(StatusCode, Json<MachineResponse>)> {
    let handler = CreateMachineHandler::new(state.machine_repo.clone());
    let machine = handler.execute(req.into()).await?;
    Ok((StatusCode::CREATED, Json(MachineResponse::from(machine))))
}

pub async fn update_machine(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(req): Json<UpdateMachineRequest>,
) -> AppResult<Json<MachineResponse>> {
    let handler = UpdateMachineHandler::new(state.machine_repo.clone());
    let machine = handler
        .execute(req.into_command(id))
        .await?
        .ok_or(AppError::Domain(crate::domain::error::DomainError::NotFound))?;
    Ok(Json(MachineResponse::from(machine)))
}

pub async fn delete_machine(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<StatusCode> {
    let handler = DeleteMachineHandler::new(state.machine_repo.clone());
    let deleted = handler.execute(DeleteMachineCommand { id }).await?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::Domain(crate::domain::error::DomainError::NotFound))
    }
}

pub async fn wake_machine(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<WakeResponse>> {
    let handler = WakeMachineHandler::new(
        state.machine_repo.clone(),
        state.history_repo.clone(),
        state.wol_svc.clone(),
    );
    let result = handler
        .execute(WakeMachineCommand {
            machine_id: id,
        })
        .await?;
    Ok(Json(WakeResponse {
        success: result.success,
        message: result.message,
    }))
}
