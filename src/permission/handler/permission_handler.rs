use crate::common::{PermissionState, ServiceG};
use crate::permission::{PermissionDTO, PermissionDTOCreate, PermissionDTOUpdate, ServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(
    State(state): State<PermissionState>,
) -> Result<Json<Vec<PermissionDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<PermissionState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PermissionDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<PermissionState>,
    Json(payload): Json<PermissionDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<PermissionState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<PermissionDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<PermissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
