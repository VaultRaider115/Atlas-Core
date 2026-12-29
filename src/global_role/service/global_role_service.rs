use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::global_role::{
    GlobalRoleDTO, GlobalRoleDTOCreate, GlobalRoleDTOUpdate, GlobalRoleModel, GlobalRoleRepo,
};
use uuid::Uuid;

const MAX_GLOBAL_ROLE_NAME_LENGTH: usize = 80;

#[derive(Debug)]
pub struct GlobalRoleService {
    pub service: Service<GlobalRoleRepo>,
}

impl GlobalRoleService {
    pub fn new(servicio: Service<GlobalRoleRepo>) -> GlobalRoleService {
        GlobalRoleService { service: servicio }
    }
}

fn validate_name(name: &str) -> Result<&str, ServiceError> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err(ServiceError::InvalidData(
            "El nombre del rol global es obligatorio",
        ));
    }
    if clean.len() > MAX_GLOBAL_ROLE_NAME_LENGTH {
        return Err(ServiceError::InvalidData(
            "El nombre del rol global no puede superar 80 caracteres",
        ));
    }
    Ok(clean)
}

impl ServiceG for GlobalRoleService {
    type Entity = GlobalRoleDTO;
    type CreateData = GlobalRoleDTOCreate;
    type UpdateData = GlobalRoleDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(GlobalRoleDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(GlobalRoleDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        let name = validate_name(&data.name)?;
        let mut role = GlobalRoleModel::new();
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
    fn trims_and_accepts_valid_global_role_name() {
        assert_eq!(validate_name("  superadmin  ").unwrap(), "superadmin");
    }

    #[test]
    fn rejects_empty_global_role_name() {
        assert!(matches!(
            validate_name("   "),
            Err(ServiceError::InvalidData(_))
        ));
    }

    #[test]
    fn rejects_too_long_global_role_name() {
        assert!(matches!(
            validate_name(&"a".repeat(81)),
            Err(ServiceError::InvalidData(_))
        ));
    }
}
