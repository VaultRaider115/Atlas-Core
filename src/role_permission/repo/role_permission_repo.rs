use crate::common::{Repo, RepoError};
use crate::role_permission::RolePermissionModel;

use sqlx::{query, query_as, query_scalar};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct RolePermissionRepo {
    repo: Arc<Repo>,
}

impl RolePermissionRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        RolePermissionRepo { repo: repository }
    }

    #[instrument(err)]
    pub async fn get_all(&self) -> Result<Vec<RolePermissionModel>, RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta =
            "SELECT role_id, permission_id FROM role_permission ORDER BY role_id, permission_id";
        query_as::<_, RolePermissionModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    pub async fn get(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<RolePermissionModel, RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT role_id, permission_id FROM role_permission WHERE role_id = $1 AND permission_id = $2";
        let result = query_as::<_, RolePermissionModel>(consulta)
            .bind(role_id)
            .bind(permission_id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    pub async fn get_role_organization_id(&self, role_id: Uuid) -> Result<Option<Uuid>, RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        query_scalar::<_, Uuid>("SELECT organization_id FROM role WHERE id = $1")
            .bind(role_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    pub async fn get_permission_organization_id(
        &self,
        permission_id: Uuid,
    ) -> Result<Option<Uuid>, RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        query_scalar::<_, Uuid>("SELECT organization_id FROM permission WHERE id = $1")
            .bind(permission_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    pub async fn create(&self, data: RolePermissionModel) -> Result<(), RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO role_permission (role_id, permission_id) VALUES ($1, $2)";
        query(command)
            .bind(data.get_role_id())
            .bind(data.get_permission_id())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    pub async fn update(
        &self,
        old_role_id: Uuid,
        old_permission_id: Uuid,
        data: RolePermissionModel,
    ) -> Result<(), RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE role_permission SET role_id = $1, permission_id = $2 WHERE role_id = $3 AND permission_id = $4";
        let result = query(command)
            .bind(data.get_role_id())
            .bind(data.get_permission_id())
            .bind(old_role_id)
            .bind(old_permission_id)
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
    pub async fn delete(&self, role_id: Uuid, permission_id: Uuid) -> Result<(), RepoError> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let result = query("DELETE FROM role_permission WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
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
