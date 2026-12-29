use crate::common::{ServiceG, TaskState};
use crate::task::{ServiceError, TaskDTO, TaskDTOCreate, TaskDTOUpdate};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(State(state): State<TaskState>) -> Result<Json<Vec<TaskDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<TaskState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TaskDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<TaskState>,
    Json(payload): Json<TaskDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<TaskState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<TaskDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<TaskState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
