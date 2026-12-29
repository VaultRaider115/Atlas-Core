use crate::common::{Repository, Service, ServiceG};
use crate::organization::{OrgDTO, OrgDTOCreate, OrgDTOUpdate, OrgModel, OrgRepo, OrgRepoError};
use uuid::Uuid;

const MAX_ORGANIZATION_NAME_LENGTH: usize = 120;

fn validate_name(name: &str) -> Result<&str, OrgServiceError> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(OrgServiceError::EmptyName);
    }
    if clean.len() > MAX_ORGANIZATION_NAME_LENGTH {
        return Err(OrgServiceError::NameTooLong);
    }
    Ok(clean)
}

#[derive(Debug)]
pub struct OrgService {
    pub service: Service<OrgRepo>,
}

impl OrgService {
    pub fn new(servicio: Service<OrgRepo>) -> OrgService {
        OrgService { service: servicio }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OrgServiceError {
    #[error(transparent)]
    Repository(#[from] OrgRepoError),

    #[error("El nombre de la organización es obligatorio")]
    EmptyName,

    #[error("El nombre de la organización no puede superar 120 caracteres")]
    NameTooLong,
}

impl ServiceG for OrgService {
    type Entity = OrgDTO;
    type CreateData = OrgDTOCreate;
    type UpdateData = OrgDTOUpdate;
    type Error = OrgServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(OrgDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(OrgDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        let name = validate_name(&data.name)?;

        let mut org = OrgModel::new();
        org.set_name(name);
        org.set_status(data.status);

        self.service.repo().create(org).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let mut org = OrgModel::new();

        if let Some(name) = data.name {
            let name = validate_name(&name)?;
            org.set_name(name);
        }

        if let Some(status) = data.status {
            org.set_status(status);
        }

        self.service.repo().update(id, org).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::validate_name;
    use crate::organization::OrgServiceError;

    #[test]
    fn validates_organization_name_length() {
        assert_eq!(validate_name("  Acme  ").unwrap(), "Acme");
        assert!(matches!(validate_name(""), Err(OrgServiceError::EmptyName)));
        assert!(matches!(
            validate_name(&"a".repeat(121)),
            Err(OrgServiceError::NameTooLong)
        ));
    }
}
