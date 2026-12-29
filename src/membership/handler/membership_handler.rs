use crate::common::{MembershipState, ServiceG};
use crate::membership::{MembershipDTO, MembershipDTOCreate, MembershipDTOUpdate, ServiceError};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub async fn get_all(
    State(state): State<MembershipState>,
) -> Result<Json<Vec<MembershipDTO>>, ServiceError> {
    Ok(Json(state.service.get_all().await?))
}

pub async fn get_by_id(
    State(state): State<MembershipState>,
    Path(id): Path<Uuid>,
) -> Result<Json<MembershipDTO>, ServiceError> {
    Ok(Json(state.service.get_by_id(id).await?))
}

pub async fn create(
    State(state): State<MembershipState>,
    Json(payload): Json<MembershipDTOCreate>,
) -> Result<StatusCode, ServiceError> {
    state.service.create(payload).await?;
    Ok(StatusCode::CREATED)
}

pub async fn update(
    State(state): State<MembershipState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<MembershipDTOUpdate>,
) -> Result<StatusCode, ServiceError> {
    state.service.update(id, payload).await?;
    Ok(StatusCode::OK)
}

pub async fn delete(
    State(state): State<MembershipState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ServiceError> {
    state.service.delete(id).await?;
    Ok(StatusCode::OK)
}
