use crate::common::session::lock_current_tx;
use sqlx::{Pool, Postgres, Transaction};
use tokio::sync::OwnedMutexGuard;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Repo {
    pool: Pool<Postgres>,
}

impl Repo {
    pub fn new(pila: Pool<Postgres>) -> Repo {
        Repo { pool: pila }
    }

    pub fn get_pool(&self) -> &Pool<Postgres> {
        &self.pool
    }

    pub async fn lock_tx(
        &self,
    ) -> OwnedMutexGuard<Option<Transaction<'static, Postgres>>> {
        lock_current_tx().await
    }
}

pub trait Repository<T> {
    type Error;

    async fn get_all(&self) -> Result<Vec<T>, Self::Error>;
    async fn get_by_id(&self, id: Uuid) -> Result<T, Self::Error>;
    async fn create(&self, data: T) -> Result<(), Self::Error>;
    async fn update(&self, id: Uuid, data: T) -> Result<(), Self::Error>;
    async fn delete(&self, id: Uuid) -> Result<(), Self::Error>;
}
