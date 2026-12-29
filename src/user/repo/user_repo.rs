use crate::common::{Repo, RepoError, Repository};
use crate::user::UserModel;

use sqlx::{Postgres, QueryBuilder, query, query_as, query_scalar};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct UserRepo {
    repo: Arc<Repo>,
}

impl UserRepo {
    #[allow(clippy::needless_pass_by_value)]
    pub fn new(repository: Arc<Repo>) -> Self {
        UserRepo { repo: repository }
    }

    #[instrument(err)]
    pub async fn global_role_exists(&self, id: Uuid) -> Result<bool, UserRepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let result = query_scalar::<_, Uuid>("SELECT id FROM global_roles WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;

        Ok(result.is_some())
    }

    #[instrument(err)]
    pub async fn get_global_role_id_by_name(
        &self,
        name: &str,
    ) -> Result<Option<Uuid>, UserRepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        query_scalar::<_, Uuid>("SELECT id FROM global_roles WHERE name = $1")
            .bind(name)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UserRepoError {
    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),

    #[error("El usuario ya existe o entra en conflicto con otro")]
    Conflict,

    #[error("La referencia enviada no existe")]
    InvalidReference,

    #[error("No hay campos para actualizar")]
    NoFieldsToUpdate,

    #[error("Usuario no encontrado")]
    UserNotFound,

    #[error("Ningún usuario fue actualizado")]
    NoRowAffected,
}

fn map_db_error(error: sqlx::Error) -> UserRepoError {
    match RepoError::from_db(error) {
        RepoError::Conflict => UserRepoError::Conflict,
        RepoError::InvalidReference => UserRepoError::InvalidReference,
        RepoError::NotFound => UserRepoError::UserNotFound,
        RepoError::Database(error) => UserRepoError::Database(error),
    }
}

impl Repository<UserModel> for UserRepo {
    type Error = UserRepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<UserModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT u.id, u.first_name, u.last_name, u.email_ciphertext, u.email_hmac, u.password_hash, u.status, u.created_by, u.global_role_id, gr.name AS global_role FROM users u INNER JOIN global_roles gr ON gr.id = u.global_role_id ORDER BY u.created_at";
        query_as::<_, UserModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(map_db_error)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: uuid::Uuid) -> Result<UserModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT u.id, u.first_name, u.last_name, u.email_ciphertext, u.email_hmac, u.password_hash, u.status, u.created_by, u.global_role_id, gr.name AS global_role FROM users u INNER JOIN global_roles gr ON gr.id = u.global_role_id WHERE u.id = $1";
        let result = query_as::<_, UserModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(map_db_error)?;

        match result {
            Some(data) => Ok(data),
            None => Err(UserRepoError::UserNotFound),
        }
    }

    #[instrument(err)]
    async fn create(&self, data: UserModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO users (first_name, last_name, email_ciphertext, email_hmac, password_hash, status, created_by, global_role_id) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)";
        query(command)
            .bind(data.get_first_name())
            .bind(data.get_last_name())
            .bind(data.get_email_ciphertext())
            .bind(data.get_email_hmac())
            .bind(data.get_password_hash())
            .bind(data.get_status())
            .bind(data.get_created_by())
            .bind(data.get_global_role_id())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(map_db_error)
    }

    #[instrument(err)]
    async fn update(&self, id: uuid::Uuid, data: UserModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let mut it: u8 = 0;
        let mut query = QueryBuilder::<Postgres>::new("UPDATE users SET ");
        {
            let mut separated = query.separated(", ");

            if !data.get_email_ciphertext().trim().is_empty()
                && !data.get_email_hmac().trim().is_empty()
            {
                separated
                    .push("email_ciphertext = ")
                    .push_bind_unseparated(data.get_email_ciphertext());

                separated
                    .push("email_hmac = ")
                    .push_bind_unseparated(data.get_email_hmac());

                it += 2;
            }

            if !data.get_first_name().trim().is_empty() {
                separated
                    .push("first_name = ")
                    .push_bind_unseparated(data.get_first_name());

                it += 1;
            }

            if !data.get_last_name().trim().is_empty() {
                separated
                    .push("last_name = ")
                    .push_bind_unseparated(data.get_last_name());

                it += 1;
            }

            if !data.get_password_hash().trim().is_empty() {
                separated
                    .push("password_hash = ")
                    .push_bind_unseparated(data.get_password_hash());

                it += 1;
            }

            if !data.get_status().trim().is_empty() {
                separated
                    .push("status = ")
                    .push_bind_unseparated(data.get_status());

                it += 1;
            }

            if *data.get_global_role_id() != Uuid::nil() {
                separated
                    .push("global_role_id = ")
                    .push_bind_unseparated(data.get_global_role_id());

                it += 1;
            }
        }
        query.push(" WHERE id = ");
        query.push_bind(id);

        if it == 0 {
            return Err(UserRepoError::NoFieldsToUpdate);
        }

        let result = query
            .build()
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            Err(UserRepoError::NoRowAffected)
        }
    }

    #[instrument(err)]
    async fn delete(&self, id: uuid::Uuid) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE users SET status = 'Inactive' WHERE id = $1";

        let result = query(command)
            .bind(id)
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            return Err(UserRepoError::NoRowAffected);
        }
    }
}
