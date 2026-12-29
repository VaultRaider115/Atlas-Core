use crate::common::{RepoError, Service, ServiceError};
use crate::role_permission::{
    RolePermissionDTO, RolePermissionDTOCreate, RolePermissionDTOUpdate, RolePermissionModel,
    RolePermissionRepo,
};
use uuid::Uuid;

#[derive(Debug)]
pub struct RolePermissionService {
    pub service: Service<RolePermissionRepo>,
}

impl RolePermissionService {
    pub fn new(servicio: Service<RolePermissionRepo>) -> RolePermissionService {
        RolePermissionService { service: servicio }
    }

    async fn ensure_same_organization(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<(), ServiceError> {
        let role_organization_id = self
            .service
            .repo()
            .get_role_organization_id(role_id)
            .await?;
        let permission_organization_id = self
            .service
            .repo()
            .get_permission_organization_id(permission_id)
            .await?;

        validate_same_organization(role_organization_id, permission_organization_id)
    }

    pub async fn get_all(&self) -> Result<Vec<RolePermissionDTO>, ServiceError> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(RolePermissionDTO::from).collect())
    }

    pub async fn get(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
    ) -> Result<RolePermissionDTO, ServiceError> {
        let result = self.service.repo().get(role_id, permission_id).await?;
        Ok(RolePermissionDTO::from(result))
    }

    pub async fn create(&self, data: RolePermissionDTOCreate) -> Result<(), ServiceError> {
        self.ensure_same_organization(data.role_id, data.permission_id)
            .await?;

        let mut role_permission = RolePermissionModel::new();
        role_permission.set_role_id(data.role_id);
        role_permission.set_permission_id(data.permission_id);

        self.service.repo().create(role_permission).await?;
        Ok(())
    }

    pub async fn update(
        &self,
        role_id: Uuid,
        permission_id: Uuid,
        data: RolePermissionDTOUpdate,
    ) -> Result<(), ServiceError> {
        if data.role_id.is_none() && data.permission_id.is_none() {
            return Err(ServiceError::InvalidData("No hay campos para actualizar"));
        }

        let mut role_permission = self.service.repo().get(role_id, permission_id).await?;

        if let Some(new_role_id) = data.role_id {
            role_permission.set_role_id(new_role_id);
        }
        if let Some(new_permission_id) = data.permission_id {
            role_permission.set_permission_id(new_permission_id);
        }

        self.ensure_same_organization(
            *role_permission.get_role_id(),
            *role_permission.get_permission_id(),
        )
        .await?;

        self.service
            .repo()
            .update(role_id, permission_id, role_permission)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, role_id: Uuid, permission_id: Uuid) -> Result<(), ServiceError> {
        self.service.repo().delete(role_id, permission_id).await?;
        Ok(())
    }
}

pub(crate) fn validate_same_organization(
    role_organization_id: Option<Uuid>,
    permission_organization_id: Option<Uuid>,
) -> Result<(), ServiceError> {
    match (role_organization_id, permission_organization_id) {
        (Some(role_org), Some(permission_org)) if role_org == permission_org => Ok(()),
        (None, _) => Err(ServiceError::Repository(RepoError::InvalidReference)),
        (_, None) => Err(ServiceError::Repository(RepoError::InvalidReference)),
        _ => Err(ServiceError::InvalidData(
            "El rol y el permiso deben pertenecer a la misma organización",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::validate_same_organization;
    use crate::common::{RepoError, ServiceError};
    use uuid::Uuid;

    #[test]
    fn accepts_role_and_permission_from_same_organization() {
        let organization_id = Uuid::new_v4();

        assert!(validate_same_organization(Some(organization_id), Some(organization_id)).is_ok());
    }

    #[test]
    fn rejects_role_and_permission_from_different_organizations() {
        let result = validate_same_organization(Some(Uuid::new_v4()), Some(Uuid::new_v4()));

        assert!(matches!(result, Err(ServiceError::InvalidData(_))));
    }

    #[test]
    fn rejects_missing_role_or_permission() {
        let result = validate_same_organization(None, Some(Uuid::new_v4()));
        assert!(matches!(
            result,
            Err(ServiceError::Repository(RepoError::InvalidReference))
        ));

        let result = validate_same_organization(Some(Uuid::new_v4()), None);
        assert!(matches!(
            result,
            Err(ServiceError::Repository(RepoError::InvalidReference))
        ));
    }
}
