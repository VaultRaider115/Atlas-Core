use crate::common::{ProjectState, ServiceG};
use crate::project::{ProjectDTO, ProjectDTOCreate, ProjectDTOUpdate, ServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(
    State(state): State<ProjectState>,
) -> Result<Json<Vec<ProjectDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<ProjectState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ProjectDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<ProjectState>,
    Json(payload): Json<ProjectDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<ProjectState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<ProjectDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<ProjectState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
