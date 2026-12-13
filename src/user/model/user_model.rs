use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(FromRow, Debug)]
pub struct UserModel {
    id: Uuid,
    first_name: String,
    last_name: String,
    email_ciphertext: String,
    email_hmac: String,
    password_hash: String,
    status: String,
    created_by: Uuid,
}

impl UserModel {
    pub fn new() -> UserModel {
        UserModel {
            id: Uuid::new_v4(),
            first_name: String::new(),
            last_name: String::new(),
            email_ciphertext: String::new(),
            email_hmac: String::new(),
            password_hash: String::new(),
            status: String::new(),
            created_by: Uuid::new_v4(),
        }
    }

    pub fn get_id(&self) -> &Uuid {
        &self.id
    }

    pub fn get_first_name(&self) -> &str {
        &self.first_name
    }

    pub fn set_first_name(&mut self, value: &str) {
        self.first_name = value.to_owned();
    }

    pub fn get_last_name(&self) -> &str {
        &self.last_name
    }

    pub fn set_last_name(&mut self, value: &str) {
        self.last_name = value.to_owned();
    }

    pub fn get_email_ciphertext(&self) -> &str {
        &self.email_ciphertext
    }

    pub fn set_email_ciphertext(&mut self, value: &str) {
        self.email_ciphertext = value.to_owned();
    }

    pub fn get_email_hmac(&self) -> &str {
        &self.email_hmac
    }

    pub fn set_email_hmac(&mut self, value: &str) {
        self.email_hmac = value.to_owned();
    }

    pub fn get_password_hash(&self) -> &str {
        &self.password_hash
    }

    pub fn set_password_hash(&mut self, value: &str) {
        self.password_hash = value.to_owned();
    }

    pub fn get_status(&self) -> &str {
        &self.status
    }

    pub fn set_status(&mut self, value: &str) {
        self.status = value.to_owned();
    }

    pub fn get_created_by(&self) -> &Uuid {
        &self.created_by
    }

    pub fn set_created_by(&mut self, created_by: &Uuid) {
        self.created_by = created_by.to_owned();
    }
}

#[derive(Serialize, Deserialize)]
pub struct UserDTO {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub created_by: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserDTOCreate {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub status: String,
    pub created_by: Uuid,
}
