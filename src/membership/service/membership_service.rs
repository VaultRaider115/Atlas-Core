use crate::common::{Repository, Service, ServiceError, ServiceG};
use crate::membership::{
    MembershipDTO, MembershipDTOCreate, MembershipDTOUpdate, MembershipModel, MembershipRepo,
};
use uuid::Uuid;

#[derive(Debug)]
pub struct MembershipService {
    pub service: Service<MembershipRepo>,
}

impl MembershipService {
    pub fn new(servicio: Service<MembershipRepo>) -> MembershipService {
        MembershipService { service: servicio }
    }

    async fn ensure_role_belongs_to_organization(
        &self,
        role_id: Uuid,
        organization_id: Uuid,
    ) -> Result<(), ServiceError> {
        let role_organization_id = self
            .service
            .repo()
            .get_role_organization_id(role_id)
            .await?;
        validate_role_organization(role_organization_id, organization_id)
    }
}

pub(crate) fn validate_role_organization(
    role_organization_id: Option<Uuid>,
    membership_organization_id: Uuid,
) -> Result<(), ServiceError> {
    match role_organization_id {
        Some(organization_id) if organization_id == membership_organization_id => Ok(()),
        _ => Err(ServiceError::InvalidData(
            "El rol no pertenece a la organización de la membresía",
        )),
    }
}

impl ServiceG for MembershipService {
    type Entity = MembershipDTO;
    type CreateData = MembershipDTOCreate;
    type UpdateData = MembershipDTOUpdate;
    type Error = ServiceError;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        Ok(result.into_iter().map(MembershipDTO::from).collect())
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(MembershipDTO::from(result))
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        self.ensure_role_belongs_to_organization(data.role_id, data.organization_id)
            .await?;

        let mut membership = MembershipModel::new();
        membership.set_user_id(data.user_id);
        membership.set_organization_id(data.organization_id);
        membership.set_role_id(data.role_id);

        self.service.repo().create(membership).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        if data.user_id.is_none() && data.organization_id.is_none() && data.role_id.is_none() {
            return Err(ServiceError::InvalidData("No hay campos para actualizar"));
        }

        let mut membership = self.service.repo().get_by_id(id).await?;

        if let Some(user_id) = data.user_id {
            membership.set_user_id(user_id);
        }
        if let Some(organization_id) = data.organization_id {
            membership.set_organization_id(organization_id);
        }
        if let Some(role_id) = data.role_id {
            membership.set_role_id(role_id);
        }

        self.ensure_role_belongs_to_organization(
            *membership.get_role_id(),
            *membership.get_organization_id(),
        )
        .await?;

        self.service.repo().update(id, membership).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::validate_role_organization;
    use crate::common::ServiceError;
    use uuid::Uuid;

    #[test]
    fn accepts_role_from_same_organization() {
        let organization_id = Uuid::new_v4();

        assert!(validate_role_organization(Some(organization_id), organization_id).is_ok());
    }

    #[test]
    fn rejects_role_from_another_organization() {
        let result = validate_role_organization(Some(Uuid::new_v4()), Uuid::new_v4());

        assert!(matches!(result, Err(ServiceError::InvalidData(_))));
    }

    #[test]
    fn rejects_nonexistent_role() {
        let result = validate_role_organization(None, Uuid::new_v4());

        assert!(matches!(result, Err(ServiceError::InvalidData(_))));
    }
}
