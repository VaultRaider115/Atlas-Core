use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::role::{RoleDTO, RoleDTOCreate, RoleDTOUpdate, RoleModel, RoleRepo};
use uuid::Uuid;

const MAX_ROLE_NAME_LENGTH: usize = 80;

fn validate_name(name: &str) -> Result<&str, ServiceError> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(ServiceError::InvalidData(
            "El nombre del rol es obligatorio",
        ));
    }
    if clean.len() > MAX_ROLE_NAME_LENGTH {
        return Err(ServiceError::InvalidData(
            "El nombre del rol no puede superar 80 caracteres",
        ));
    }
    Ok(clean)
}

#[derive(Debug)]
pub struct RoleService {
    pub service: Service<RoleRepo>,
}

impl RoleService {
    pub fn new(servicio: Service<RoleRepo>) -> RoleService {
        RoleService { service: servicio }
    }
}

impl ServiceG for RoleService {
    type Entity = RoleDTO;
    type CreateData = RoleDTOCreate;
    type UpdateData = RoleDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(RoleDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(RoleDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        let name = validate_name(&data.name)?;

        let mut role = RoleModel::new();
        role.set_organization_id(data.organization_id);
        role.set_name(name);

        self.service.repo().create(role).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let name = data
            .name
            .ok_or(ServiceError::InvalidData("No hay campos para actualizar"))?;
        let name = validate_name(&name)?;

        let mut role = self.service.repo().get_by_id(id).await?;
        role.set_name(name);

        self.service.repo().update(id, role).await?;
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
    use crate::common::ServiceError;

    #[test]
    fn validates_role_name_limits() {
        assert_eq!(validate_name("  admin  ").unwrap(), "admin");
        assert!(matches!(
            validate_name("   "),
            Err(ServiceError::InvalidData(_))
        ));
        assert!(matches!(
            validate_name(&"a".repeat(81)),
            Err(ServiceError::InvalidData(_))
        ));
    }
}
