use crate::common::{Repository, Service, ServiceG};
use crate::security::{
    Argon2IdError, EncryptionError, HMACError, PasswordPolicyError, decrypt_email, encrypt_email,
    hash_password, normalize_password_bytes, sign_email,
};
use crate::user::{UserDTO, UserDTOCreate, UserModel, UserRepo, UserRepoError};
use uuid::Uuid;

pub const DEFAULT_GLOBAL_ROLE: &str = "cliente";

#[derive(Debug)]
pub struct UserService {
    pub service: Service<UserRepo>,
}

impl UserService {
    pub fn new(servicio: Service<UserRepo>) -> UserService {
        UserService { service: servicio }
    }

    async fn resolve_global_role_id(
        &self,
        requested: Option<Uuid>,
    ) -> Result<Uuid, UserServiceError> {
        let default_role_id = if requested.is_none() {
            self.service
                .repo()
                .get_global_role_id_by_name(DEFAULT_GLOBAL_ROLE)
                .await?
        } else {
            None
        };

        let requested_exists = match requested {
            Some(id) => self.service.repo().global_role_exists(id).await?,
            None => false,
        };

        select_global_role_id(requested, requested_exists, default_role_id)
    }

    async fn validate_optional_global_role_id(
        &self,
        requested: Option<Uuid>,
    ) -> Result<Option<Uuid>, UserServiceError> {
        match requested {
            Some(id) => {
                if self.service.repo().global_role_exists(id).await? {
                    Ok(Some(id))
                } else {
                    Err(UserServiceError::GlobalRoleNotFound)
                }
            }
            None => Ok(None),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum UserServiceError {
    #[error(transparent)]
    Repository(#[from] UserRepoError),

    #[error(transparent)]
    PasswordHash(#[from] Argon2IdError),

    #[error(transparent)]
    EmailEncryption(#[from] EncryptionError),

    #[error(transparent)]
    EmailHMAC(#[from] HMACError),

    #[error(transparent)]
    PasswordPolicy(#[from] PasswordPolicyError),

    #[error("Estado de usuario inválido; valores permitidos: Active, Pending, Inactive")]
    InvalidStatus,

    #[error("El rol global indicado no existe")]
    GlobalRoleNotFound,

    #[error("No existe el rol global por defecto 'cliente'")]
    DefaultGlobalRoleNotFound,

    #[error("El correo electrónico no es válido")]
    InvalidEmail,

    #[error("El nombre y el apellido del usuario son obligatorios")]
    InvalidName,
}

pub(crate) fn validate_email(email: &str) -> Result<(), UserServiceError> {
    if email.is_empty() || email.trim() != email {
        return Err(UserServiceError::InvalidEmail);
    }
    if email.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(UserServiceError::InvalidEmail);
    }

    let mut parts = email.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();

    if parts.next().is_some() || local.is_empty() || domain.is_empty() {
        return Err(UserServiceError::InvalidEmail);
    }
    if local.len() > 64 || domain.len() > 255 {
        return Err(UserServiceError::InvalidEmail);
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Err(UserServiceError::InvalidEmail);
    }
    if !local
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(c))
    {
        return Err(UserServiceError::InvalidEmail);
    }
    if domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return Err(UserServiceError::InvalidEmail);
    }
    if !domain.split('.').all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    }) {
        return Err(UserServiceError::InvalidEmail);
    }

    Ok(())
}

pub(crate) fn parse_user_status(value: &str) -> Result<&'static str, UserServiceError> {
    let value = value.trim();

    if value.eq_ignore_ascii_case("Active") {
        Ok("Active")
    } else if value.eq_ignore_ascii_case("Pending") {
        Ok("Pending")
    } else if value.eq_ignore_ascii_case("Inactive") {
        Ok("Inactive")
    } else {
        Err(UserServiceError::InvalidStatus)
    }
}

pub(crate) fn resolve_create_status(value: &str) -> Result<&'static str, UserServiceError> {
    if value.trim().is_empty() {
        Ok("Pending")
    } else {
        parse_user_status(value)
    }
}

pub(crate) fn select_global_role_id(
    requested: Option<Uuid>,
    requested_exists: bool,
    default_role_id: Option<Uuid>,
) -> Result<Uuid, UserServiceError> {
    match requested {
        Some(id) if requested_exists => Ok(id),
        Some(_) => Err(UserServiceError::GlobalRoleNotFound),
        None => default_role_id.ok_or(UserServiceError::DefaultGlobalRoleNotFound),
    }
}

pub(crate) fn apply_global_role_update(user: &mut UserModel, global_role_id: Option<Uuid>) {
    if let Some(id) = global_role_id {
        user.set_global_role_id(id);
    }
}

impl ServiceG for UserService {
    type Entity = UserDTO;
    type CreateData = UserDTOCreate;
    type Error = UserServiceError;
    type UpdateData = UserDTOCreate;

    async fn get_all(&self) -> Result<Vec<Self::Entity>, Self::Error> {
        let result = self.service.repo().get_all().await?;
        let mut vector: Vec<UserDTO> = Vec::new();
        for user in result.iter() {
            let dto = UserDTO {
                id: *user.get_id(),
                email: decrypt_email(user.get_email_ciphertext())?,
                first_name: user.get_first_name().to_string(),
                last_name: user.get_last_name().to_string(),
                created_by: user.get_created_by(),
                global_role_id: *user.get_global_role_id(),
                global_role: user.get_global_role().to_string(),
            };
            vector.push(dto);
        }
        Ok(vector)
    }

    async fn get_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error> {
        let result = self.service.repo().get_by_id(id).await?;
        Ok(UserDTO {
            id: *result.get_id(),
            email: decrypt_email(result.get_email_ciphertext())?,
            first_name: result.get_first_name().to_string(),
            last_name: result.get_last_name().to_string(),
            created_by: result.get_created_by(),
            global_role_id: *result.get_global_role_id(),
            global_role: result.get_global_role().to_string(),
        })
    }

    async fn create(&self, data: Self::CreateData) -> Result<(), Self::Error> {
        validate_email(&data.email)?;
        if data.first_name.trim().is_empty() || data.last_name.trim().is_empty() {
            return Err(UserServiceError::InvalidName);
        }
        let normalized_password = normalize_password_bytes(data.password.as_bytes())?;
        let status = resolve_create_status(&data.status)?;
        let global_role_id = self.resolve_global_role_id(data.global_role_id).await?;

        let mut user = UserModel::new();
        user.set_email_ciphertext(&encrypt_email(&data.email)?);
        user.set_email_hmac(&sign_email(&data.email)?);
        user.set_password_hash(&hash_password(&normalized_password)?);
        user.set_first_name(&data.first_name);
        user.set_last_name(&data.last_name);
        user.set_status(status);
        user.set_created_by(data.created_by);
        user.set_global_role_id(global_role_id);

        self.service.repo().create(user).await?;
        Ok(())
    }

    async fn update(&self, id: Uuid, data: Self::UpdateData) -> Result<(), Self::Error> {
        if !data.email.trim().is_empty() {
            validate_email(&data.email)?;
        }
        let global_role_id = self
            .validate_optional_global_role_id(data.global_role_id)
            .await?;
        let normalized_password = if data.password.is_empty() {
            None
        } else {
            Some(normalize_password_bytes(data.password.as_bytes())?)
        };
        let status = if data.status.trim().is_empty() {
            None
        } else {
            Some(parse_user_status(&data.status)?)
        };

        let mut user = UserModel::new();

        if !data.email.trim().is_empty() {
            user.set_email_ciphertext(&encrypt_email(&data.email)?);
            user.set_email_hmac(&sign_email(&data.email)?);
        }

        if let Some(password) = normalized_password {
            user.set_password_hash(&hash_password(&password)?);
        }

        if !data.first_name.trim().is_empty() {
            user.set_first_name(&data.first_name);
        }

        if !data.last_name.trim().is_empty() {
            user.set_last_name(&data.last_name);
        }

        if let Some(status) = status {
            user.set_status(status);
        }

        apply_global_role_update(&mut user, global_role_id);

        self.service.repo().update(id, user).await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<(), Self::Error> {
        self.service.repo().delete(id).await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        UserDTO, UserServiceError, apply_global_role_update, parse_user_status,
        resolve_create_status, select_global_role_id, validate_email,
    };
    use crate::user::{UserDTOCreate, UserModel};
    use uuid::Uuid;

    #[test]
    fn create_dto_accepts_optional_global_role_id() {
        let data: UserDTOCreate = serde_json::from_str(
            r#"{"email":"ada@example.com","password":"una contraseña larga","first_name":"Ada","last_name":"Lovelace","status":"Active","global_role_id":"3fa85f64-5717-4562-b3fc-2c963f66afa6"}"#,
        )
        .unwrap();

        assert_eq!(
            data.global_role_id,
            Some(Uuid::parse_str("3fa85f64-5717-4562-b3fc-2c963f66afa6").unwrap())
        );
        assert!(data.created_by.is_none());
    }

    #[test]
    fn create_dto_defaults_global_role_id_to_none() {
        let data: UserDTOCreate = serde_json::from_str(
            r#"{"email":"ada@example.com","password":"una contraseña larga","first_name":"Ada","last_name":"Lovelace","status":"Active"}"#,
        )
        .unwrap();

        assert!(data.global_role_id.is_none());
    }

    #[test]
    fn create_uses_requested_global_role_when_it_exists() {
        let role_id = Uuid::new_v4();
        let default_id = Uuid::new_v4();

        let selected = select_global_role_id(Some(role_id), true, Some(default_id)).unwrap();

        assert_eq!(selected, role_id);
    }

    #[test]
    fn create_uses_cliente_when_global_role_is_omitted() {
        let default_id = Uuid::new_v4();

        let selected = select_global_role_id(None, false, Some(default_id)).unwrap();

        assert_eq!(selected, default_id);
    }

    #[test]
    fn create_rejects_unknown_global_role() {
        let result = select_global_role_id(Some(Uuid::new_v4()), false, Some(Uuid::new_v4()));

        assert!(matches!(result, Err(UserServiceError::GlobalRoleNotFound)));
    }

    #[test]
    fn create_rejects_missing_default_global_role() {
        let result = select_global_role_id(None, false, None);

        assert!(matches!(
            result,
            Err(UserServiceError::DefaultGlobalRoleNotFound)
        ));
    }

    #[test]
    fn update_changes_global_role_only_when_informed() {
        let mut user = UserModel::new();

        apply_global_role_update(&mut user, None);
        assert_eq!(*user.get_global_role_id(), Uuid::nil());

        let role_id = Uuid::new_v4();
        apply_global_role_update(&mut user, Some(role_id));
        assert_eq!(*user.get_global_role_id(), role_id);
    }

    #[test]
    fn user_dto_serializes_global_role_fields() {
        let role_id = Uuid::new_v4();
        let dto = UserDTO {
            id: Uuid::new_v4(),
            email: "ada@example.com".to_owned(),
            first_name: "Ada".to_owned(),
            last_name: "Lovelace".to_owned(),
            created_by: None,
            global_role_id: role_id,
            global_role: "cliente".to_owned(),
        };

        let value = serde_json::to_value(dto).unwrap();
        assert_eq!(value["global_role_id"], role_id.to_string());
        assert_eq!(value["global_role"], "cliente");
    }

    #[test]
    fn user_status_is_case_insensitive_and_canonicalized() {
        assert_eq!(parse_user_status("active").unwrap(), "Active");
        assert_eq!(parse_user_status("PENDING").unwrap(), "Pending");
        assert_eq!(parse_user_status(" Inactive ").unwrap(), "Inactive");
        assert!(matches!(
            parse_user_status("enabled"),
            Err(UserServiceError::InvalidStatus)
        ));
        assert_eq!(resolve_create_status("").unwrap(), "Pending");
        assert_eq!(resolve_create_status("active").unwrap(), "Active");
    }

    #[test]
    fn validates_email_format_like_atlas_tenant() {
        assert!(validate_email("ada@example.com").is_ok());
        assert!(validate_email("ada.lovelace+tag@sub.example.com").is_ok());

        for invalid in [
            "",
            " ada@example.com",
            "ada@example.com ",
            "ada",
            "@example.com",
            "ada@",
            "a@b@c.com",
            "ada@-example.com",
            "ada@example..com",
            "ada example@test.com",
        ] {
            assert!(
                matches!(validate_email(invalid), Err(UserServiceError::InvalidEmail)),
                "expected invalid email: {invalid}"
            );
        }
    }
}
