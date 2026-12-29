use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::permission::{
    PermissionDTO, PermissionDTOCreate, PermissionDTOUpdate, PermissionModel, PermissionRepo,
};
use uuid::Uuid;

const MAX_PERMISSION_NAME_LENGTH: usize = 80;

fn validate_name(name: &str) -> Result<&str, ServiceError> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(ServiceError::InvalidData(
            "El nombre del permiso es obligatorio",
        ));
    }
    if clean.len() > MAX_PERMISSION_NAME_LENGTH {
        return Err(ServiceError::InvalidData(
            "El nombre del permiso no puede superar 80 caracteres",
        ));
    }
    Ok(clean)
}

#[derive(Debug)]
pub struct PermissionService {
    pub service: Service<PermissionRepo>,
}

impl PermissionService {
    pub fn new(servicio: Service<PermissionRepo>) -> PermissionService {
        PermissionService { service: servicio }
    }
}

impl ServiceG for PermissionService {
    type Entity = PermissionDTO;
    type CreateData = PermissionDTOCreate;
    type UpdateData = PermissionDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(PermissionDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(PermissionDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        let name = validate_name(&data.name)?;

        let mut permission = PermissionModel::new();
        permission.set_organization_id(data.organization_id);
        permission.set_name(name);

        self.service.repo().create(permission).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        let name = data
            .name
            .ok_or(ServiceError::InvalidData("No hay campos para actualizar"))?;
        let name = validate_name(&name)?;

        let mut permission = self.service.repo().get_by_id(id).await?;
        permission.set_name(name);

        self.service.repo().update(id, permission).await?;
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
    fn validates_permission_name_limits() {
        assert_eq!(validate_name("  project.read  ").unwrap(), "project.read");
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
