use crate::common::RolePermissionState;
use crate::role_permission::{
    RolePermissionDTO, RolePermissionDTOCreate, RolePermissionDTOUpdate, ServiceError,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(
    State(state): State<RolePermissionState>,
) -> Result<Json<Vec<RolePermissionDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get(
    State(state): State<RolePermissionState>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<RolePermissionDTO>, ServiceError> {
    Ok(Json(state.service.get(role_id, permission_id).await?))
}

pub async fn create(
    State(state): State<RolePermissionState>,
    Json(payload): Json<RolePermissionDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<RolePermissionState>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<RolePermissionDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state
        .service
        .update(role_id, permission_id, payload)
        .await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<RolePermissionState>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(role_id, permission_id).await?;
    Ok(StatusCode::OK)
}
