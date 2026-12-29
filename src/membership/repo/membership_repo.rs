use crate::common::{Repo, RepoError, Repository};
use crate::membership::MembershipModel;

use sqlx::{query, query_as, query_scalar};
use std::sync::Arc;
use tracing::instrument;
use uuid::Uuid;

#[derive(Debug)]
pub struct MembershipRepo {
    repo: Arc<Repo>,
}

impl MembershipRepo {
    pub fn new(repository: Arc<Repo>) -> Self {
        MembershipRepo { repo: repository }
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
}

impl Repository<MembershipModel> for MembershipRepo {
    type Error = RepoError;

    #[instrument(err)]
    async fn get_all(&self) -> Result<Vec<MembershipModel>, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta =
            "SELECT id, user_id, organization_id, role_id FROM membership ORDER BY created_at";
        query_as::<_, MembershipModel>(consulta)
            .fetch_all(&mut **tx)
            .await
            .map_err(RepoError::Database)
    }

    #[instrument(err)]
    async fn get_by_id(&self, id: Uuid) -> Result<MembershipModel, Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let consulta = "SELECT id, user_id, organization_id, role_id FROM membership WHERE id = $1";
        let result = query_as::<_, MembershipModel>(consulta)
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;

        result.ok_or(RepoError::NotFound)
    }

    #[instrument(err)]
    async fn create(&self, data: MembershipModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command =
            "INSERT INTO membership (user_id, organization_id, role_id) VALUES ($1, $2, $3)";
        query(command)
            .bind(data.get_user_id())
            .bind(data.get_organization_id())
            .bind(data.get_role_id())
            .execute(&mut **tx)
            .await
            .map(|_| ())
            .map_err(RepoError::from_db)
    }

    #[instrument(err)]
    async fn update(&self, id: Uuid, data: MembershipModel) -> Result<(), Self::Error> {
        let mut guard = self.repo.lock_tx().await;
        let tx = guard.as_mut().expect("Sesión sin transacción activa");
        let command =
            "UPDATE membership SET user_id = $1, organization_id = $2, role_id = $3 WHERE id = $4";
        let result = query(command)
            .bind(data.get_user_id())
            .bind(data.get_organization_id())
            .bind(data.get_role_id())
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
        let result = query("DELETE FROM membership WHERE id = $1")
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
