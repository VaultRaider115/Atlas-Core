use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Recurso no encontrado")]
    NotFound,

    #[error("El recurso ya existe o entra en conflicto con otro")]
    Conflict,

    #[error("La referencia enviada no existe")]
    InvalidReference,
}

impl RepoError {
    pub fn from_db(error: sqlx::Error) -> Self {
        if let Some(db) = error.as_database_error() {
            if db.is_unique_violation() {
                return RepoError::Conflict;
            }
            if db.is_foreign_key_violation() || db.is_check_violation() {
                return RepoError::InvalidReference;
            }
        }
        RepoError::Database(error)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error(transparent)]
    Repository(#[from] RepoError),

    #[error("{0}")]
    InvalidData(&'static str),
}

impl IntoResponse for ServiceError {
    fn into_response(self) -> Response {
        let status = match self {
            ServiceError::Repository(RepoError::NotFound) => StatusCode::NOT_FOUND,
            ServiceError::Repository(RepoError::Conflict) => StatusCode::CONFLICT,
            ServiceError::Repository(RepoError::InvalidReference) => StatusCode::BAD_REQUEST,
            ServiceError::Repository(RepoError::Database(_)) => StatusCode::INTERNAL_SERVER_ERROR,
            ServiceError::InvalidData(_) => StatusCode::BAD_REQUEST,
        };

        status.into_response()
    }
}
