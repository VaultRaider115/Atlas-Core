use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct GlobalRoleModel {
    id: Uuid,
    name: String,
}

impl GlobalRoleModel {
    pub fn new() -> GlobalRoleModel {
        GlobalRoleModel {
            id: Uuid::new_v4(),
            name: String::new(),
        }
    }

    pub fn get_id(&self) -> &Uuid {
        &self.id
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, value: &str) {
        self.name = value.to_owned();
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GlobalRoleDTO {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GlobalRoleDTOCreate {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GlobalRoleDTOUpdate {
    pub name: Option<String>,
}

impl From<GlobalRoleModel> for GlobalRoleDTO {
    fn from(role: GlobalRoleModel) -> Self {
        GlobalRoleDTO {
            id: *role.get_id(),
            name: role.get_name().to_owned(),
        }
    }
}
