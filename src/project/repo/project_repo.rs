use crate::common::{Repo, RepoError, Repository};
use crate::project::ProjectModel;

use sqlx::{query, query_as};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct ProjectRepo {
    repo: Arc<Repo>,
}

impl ProjectRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        ProjectRepo { repo: repository }
    }
}

impl Repository<ProjectModel> for ProjectRepo {
    type Error = RepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<ProjectModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, organization_id, name, description, status FROM project ORDER BY created_at";
        query_as::<_, ProjectModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<ProjectModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta =
            "SELECT id, organization_id, name, description, status FROM project WHERE id = $1";
        let result = query_as::<_, ProjectModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: ProjectModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO project (organization_id, name, description, status) VALUES ($1, $2, $3, $4)";
        query(command)
            .bind(data.get_organization_id())
            .bind(data.get_name())
            .bind(data.get_description())
            .bind(data.get_status())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: ProjectModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE project SET organization_id = $1, name = $2, description = $3, status = $4 WHERE id = $5";
        let result = query(command)
            .bind(data.get_organization_id())
            .bind(data.get_name())
            .bind(data.get_description())
            .bind(data.get_status())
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
        let result = query("DELETE FROM project WHERE id = $1")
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
