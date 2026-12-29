use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct RolePermissionModel {
    role_id: Uuid,
    permission_id: Uuid,
}

impl RolePermissionModel {
    pub fn new() -> RolePermissionModel {
        RolePermissionModel {
            role_id: Uuid::nil(),
            permission_id: Uuid::nil(),
        }
    }

    pub fn get_role_id(&self) -> &Uuid {
        &self.role_id
    }

    pub fn set_role_id(&mut self, value: Uuid) {
        self.role_id = value;
    }

    pub fn get_permission_id(&self) -> &Uuid {
        &self.permission_id
    }

    pub fn set_permission_id(&mut self, value: Uuid) {
        self.permission_id = value;
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RolePermissionDTO {
    pub role_id: Uuid,
    pub permission_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RolePermissionDTOCreate {
    pub role_id: Uuid,
    pub permission_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RolePermissionDTOUpdate {
    pub role_id: Option<Uuid>,
    pub permission_id: Option<Uuid>,
}

impl From<RolePermissionModel> for RolePermissionDTO {
    fn from(role_permission: RolePermissionModel) -> Self {
        RolePermissionDTO {
            role_id: *role_permission.get_role_id(),
            permission_id: *role_permission.get_permission_id(),
        }
    }
}
