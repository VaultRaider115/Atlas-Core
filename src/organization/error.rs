use crate::organization::{OrgRepoError, OrgServiceError};

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for OrgServiceError {
    fn into_response(self) -> Response {
        let status = match self {
            OrgServiceError::EmptyName | OrgServiceError::NameTooLong => StatusCode::BAD_REQUEST,
            OrgServiceError::Repository(OrgRepoError::OrgNotFound) => StatusCode::NOT_FOUND,
            OrgServiceError::Repository(OrgRepoError::NoFieldsToUpdate)
            | OrgServiceError::Repository(OrgRepoError::InvalidReference) => {
                StatusCode::BAD_REQUEST
            }
            OrgServiceError::Repository(OrgRepoError::NameTaken) => StatusCode::CONFLICT,
            OrgServiceError::Repository(OrgRepoError::Database(_)) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        status.into_response()
    }
}
