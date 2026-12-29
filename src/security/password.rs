use unicode_normalization::UnicodeNormalization;

pub const PASSWORD_MIN_CHARS: usize = 15;
pub const PASSWORD_MAX_CHARS: usize = 128;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PasswordPolicyError {
    #[error("La contraseña no es UTF-8 válido")]
    InvalidUtf8,

    #[error(
        "La contraseña debe tener entre {PASSWORD_MIN_CHARS} y {PASSWORD_MAX_CHARS} caracteres Unicode"
    )]
    InvalidLength { length: usize },
}

/// Valida los bytes UTF-8 de la contraseña, la normaliza a NFC y comprueba
/// que su longitud en caracteres Unicode esté entre 15 y 128.
pub fn normalize_password_bytes(bytes: &[u8]) -> Result<String, PasswordPolicyError> {
    let password = std::str::from_utf8(bytes).map_err(|_| PasswordPolicyError::InvalidUtf8)?;
    normalize_password(password)
}

/// Normaliza una contraseña ya decodificada como UTF-8 a NFC y valida su longitud.
pub fn normalize_password(password: &str) -> Result<String, PasswordPolicyError> {
    let normalized: String = password.nfc().collect();
    let length = normalized.chars().count();

    if !(PASSWORD_MIN_CHARS..=PASSWORD_MAX_CHARS).contains(&length) {
        return Err(PasswordPolicyError::InvalidLength { length });
    }

    Ok(normalized)
}

#[cfg(test)]
mod tests {
    use super::{
        PASSWORD_MAX_CHARS, PASSWORD_MIN_CHARS, PasswordPolicyError, normalize_password,
        normalize_password_bytes,
    };

    #[test]
    fn normalizes_decomposed_text_to_nfc() {
        let decomposed = "e\u{301}".repeat(PASSWORD_MIN_CHARS);
        let normalized = normalize_password(&decomposed).unwrap();

        assert_eq!(normalized, "é".repeat(PASSWORD_MIN_CHARS));
        assert_eq!(normalized.chars().count(), PASSWORD_MIN_CHARS);
    }

    #[test]
    fn accepts_boundary_lengths() {
        assert!(normalize_password(&"a".repeat(PASSWORD_MIN_CHARS)).is_ok());
        assert!(normalize_password(&"a".repeat(PASSWORD_MAX_CHARS)).is_ok());
    }

    #[test]
    fn rejects_passwords_outside_length_range() {
        assert_eq!(
            normalize_password(&"a".repeat(PASSWORD_MIN_CHARS - 1)),
            Err(PasswordPolicyError::InvalidLength {
                length: PASSWORD_MIN_CHARS - 1
            })
        );
        assert_eq!(
            normalize_password(&"a".repeat(PASSWORD_MAX_CHARS + 1)),
            Err(PasswordPolicyError::InvalidLength {
                length: PASSWORD_MAX_CHARS + 1
            })
        );
    }

    #[test]
    fn measures_length_after_nfc_normalization() {
        let decomposed = "e\u{301}".repeat(PASSWORD_MAX_CHARS + 1);
        assert_eq!(
            normalize_password(&decomposed),
            Err(PasswordPolicyError::InvalidLength {
                length: PASSWORD_MAX_CHARS + 1
            })
        );
    }

    #[test]
    fn rejects_invalid_utf8_bytes() {
        assert_eq!(
            normalize_password_bytes(&[0xff, 0xfe, 0xfd]),
            Err(PasswordPolicyError::InvalidUtf8)
        );
    }
}
