use crate::common::{Repo, RepoError, Repository};
use crate::global_role::GlobalRoleModel;

use sqlx::{query, query_as};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct GlobalRoleRepo {
    repo: Arc<Repo>,
}

impl GlobalRoleRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        GlobalRoleRepo { repo: repository }
    }
}

impl Repository<GlobalRoleModel> for GlobalRoleRepo {
    type Error = RepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<GlobalRoleModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, name FROM global_roles ORDER BY name";
        query_as::<_, GlobalRoleModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<GlobalRoleModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, name FROM global_roles WHERE id = $1";
        let result = query_as::<_, GlobalRoleModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: GlobalRoleModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO global_roles (name) VALUES ($1)";
        query(command)
            .bind(data.get_name())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: GlobalRoleModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE global_roles SET name = $1 WHERE id = $2";
        let result = query(command)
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
        let result = query("DELETE FROM global_roles WHERE id = $1")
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
