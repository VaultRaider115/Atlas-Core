use crate::user::{UserRepoError, UserServiceError};

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

impl IntoResponse for UserServiceError {
    fn into_response(self) -> Response {
        let status = match self {
            UserServiceError::Repository(UserRepoError::UserNotFound)
            | UserServiceError::Repository(UserRepoError::NoRowAffected) => StatusCode::NOT_FOUND,
            UserServiceError::Repository(UserRepoError::NoFieldsToUpdate)
            | UserServiceError::Repository(UserRepoError::InvalidReference)
            | UserServiceError::PasswordPolicy(_)
            | UserServiceError::InvalidStatus
            | UserServiceError::GlobalRoleNotFound
            | UserServiceError::InvalidEmail
            | UserServiceError::InvalidName => StatusCode::BAD_REQUEST,
            UserServiceError::Repository(UserRepoError::Conflict) => StatusCode::CONFLICT,
            UserServiceError::Repository(UserRepoError::Database(_))
            | UserServiceError::PasswordHash(_)
            | UserServiceError::EmailEncryption(_)
            | UserServiceError::EmailHMAC(_)
            | UserServiceError::DefaultGlobalRoleNotFound => StatusCode::INTERNAL_SERVER_ERROR,
        };

        status.into_response()
    }
}
