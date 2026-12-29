use crate::common::{GlobalRoleState, ServiceG};
use crate::global_role::{GlobalRoleDTO, GlobalRoleDTOCreate, GlobalRoleDTOUpdate, ServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(
    State(state): State<GlobalRoleState>,
) -> Result<Json<Vec<GlobalRoleDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<GlobalRoleState>,
    Path(id): Path<Uuid>,
) -> Result<Json<GlobalRoleDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<GlobalRoleState>,
    Json(payload): Json<GlobalRoleDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<GlobalRoleState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<GlobalRoleDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<GlobalRoleState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
