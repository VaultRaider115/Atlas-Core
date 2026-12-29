use crate::common::{Repo, RepoError, Repository};
use crate::permission::PermissionModel;

use sqlx::{query, query_as};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct PermissionRepo {
    repo: Arc<Repo>,
}

impl PermissionRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        PermissionRepo { repo: repository }
    }
}

impl Repository<PermissionModel> for PermissionRepo {
    type Error = RepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<PermissionModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, organization_id, name FROM permission ORDER BY created_at";
        query_as::<_, PermissionModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<PermissionModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, organization_id, name FROM permission WHERE id = $1";
        let result = query_as::<_, PermissionModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: PermissionModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO permission (organization_id, name) VALUES ($1, $2)";
        query(command)
            .bind(data.get_organization_id())
            .bind(data.get_name())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: PermissionModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE permission SET organization_id = $1, name = $2 WHERE id = $3";
        let result = query(command)
            .bind(data.get_organization_id())
            .bind(data.get_name())
            .bind(id)
            .execute(&mut **tx)
            .await
            .map_err(RepoError::from_db)?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            Err(RepoError::NotFound)
        }
    }

    #[instrument(err)]
    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let result = query("DELETE FROM permission WHERE id = $1")
            .bind(id)
            .execute(&mut **tx)
            .await
            .map_err(RepoError::from_db)?;

        if result.rows_affected() > 0 {
            Ok(())
        } else {
            Err(RepoError::NotFound)
        }
    }
}
