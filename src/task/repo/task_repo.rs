use crate::common::{Repo, RepoError, Repository};
use crate::task::TaskModel;

use sqlx::{query, query_as};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct TaskRepo {
    repo: Arc<Repo>,
}

impl TaskRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        TaskRepo { repo: repository }
    }
}

impl Repository<TaskModel> for TaskRepo {
    type Error = RepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<TaskModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, organization_id, project_id, title, description, status FROM task ORDER BY created_at";
        query_as::<_, TaskModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<TaskModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, organization_id, project_id, title, description, status FROM task WHERE id = $1";
        let result = query_as::<_, TaskModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: TaskModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "INSERT INTO task (organization_id, project_id, title, description, status) VALUES ($1, $2, $3, $4, $5)";
        query(command)
            .bind(data.get_organization_id())
            .bind(data.get_project_id())
            .bind(data.get_title())
            .bind(data.get_description())
            .bind(data.get_status())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: TaskModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command = "UPDATE task SET organization_id = $1, project_id = $2, title = $3, description = $4, status = $5 WHERE id = $6";
        let result = query(command)
            .bind(data.get_organization_id())
            .bind(data.get_project_id())
            .bind(data.get_title())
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
        let result = query("DELETE FROM task WHERE id = $1")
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
