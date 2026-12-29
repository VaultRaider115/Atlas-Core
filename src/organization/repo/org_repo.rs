use crate::common::{Repo, RepoError, Repository};
use crate::organization::OrgModel;

use sqlx::{Postgres, QueryBuilder, query, query_as};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct OrgRepo {
    repo: Arc<Repo>,
}

impl OrgRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        OrgRepo { repo: repository }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OrgRepoError {
    #[error("Error de base de datos: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Ya existe una organización con ese nombre")]
    NameTaken,

    #[error("No hay campos para actualizar")]
    NoFieldsToUpdate,

    #[error("Organización no encontrada")]
    OrgNotFound,

    #[error("La referencia enviada no existe")]
    InvalidReference,
}

fn map_db_error(error: sqlx::Error) -> OrgRepoError {
    match RepoError::from_db(error) {
        RepoError::Conflict => OrgRepoError::NameTaken,
        RepoError::InvalidReference => OrgRepoError::InvalidReference,
        RepoError::NotFound => OrgRepoError::OrgNotFound,
        RepoError::Database(error) => OrgRepoError::Database(error),
    }
}

impl Repository<OrgModel> for OrgRepo {
    type Error = OrgRepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<OrgModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta =
            "SELECT id, name, status, created_at, updated_at FROM organization ORDER BY created_at";
        query_as::<_, OrgModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(OrgRepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<OrgModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta =
            "SELECT id, name, status, created_at, updated_at FROM organization WHERE id = $1";
        let result = query_as::<_, OrgModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(OrgRepoError::OrgNotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: OrgModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO organization (name, status) VALUES ($1, $2)";
        query(command)
            .bind(data.get_name())
            .bind(data.get_status().unwrap_or(true))
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(map_db_error)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: OrgModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let mut fields: u8 = 0;
        let mut query = QueryBuilder::<Postgres>::new("UPDATE organization SET ");
        {
            let mut separated = query.separated(", ");

            if !data.get_name().trim().is_empty() {
                separated
                    .push("name = ")
                    .push_bind_unseparated(data.get_name());
                fields += 1;
            }

            if let Some(status) = data.get_status() {
                separated.push("status = ").push_bind_unseparated(status);
                fields += 1;
            }
        }

        if fields == 0 {
            return Err(OrgRepoError::NoFieldsToUpdate);
        }

        query.push(" WHERE id = ").push_bind(id);

        let result = query
            .build()
            .execute(&mut **tx)
            .await
            .map_err(map_db_error)?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            Err(OrgRepoError::OrgNotFound)
        }
    }

    #[instrument(err)]
    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE organization SET status = false WHERE id = $1";

        let result = query(command)
            .bind(id)
            .execute(&mut **tx)
            .await?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            Err(OrgRepoError::OrgNotFound)
        }
    }
}
