use crate::common::{RoleState, ServiceG};
use crate::role::{RoleDTO, RoleDTOCreate, RoleDTOUpdate, ServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(State(state): State<RoleState>) -> Result<Json<Vec<RoleDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<RoleState>,
    Path(id): Path<Uuid>,
) -> Result<Json<RoleDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<RoleState>,
    Json(payload): Json<RoleDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<RoleState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<RoleDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<RoleState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
