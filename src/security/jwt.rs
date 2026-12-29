use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::sync::LazyLock;
use time::OffsetDateTime;
use tracing::instrument;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub static JWT_KEY: LazyLock<Vec<u8>> = LazyLock::new(initialize_jwt_key);

#[instrument]
fn initialize_jwt_key() -> Vec<u8> {
    dotenvy::dotenv().ok();

    let key = std::env::var("JWT_KEY").expect("JWT_KEY no está configurada");

    assert_eq!(
        key.len(),
        64,
        "JWT_KEY debe contener exactamente 64 caracteres hexadecimales"
    );

    hex::decode(key).expect("JWT_KEY no es hexadecimal válido")
}

#[derive(Debug, Clone)]
pub struct JwtClaims {
    pub user_id: Uuid,
    pub global_role: String,
}

#[derive(Debug, thiserror::Error)]
pub enum JwtError {
    #[error("Token inválido o expirado")]
    InvalidToken,
}

#[instrument(err)]
pub fn verify_token(token: &str) -> Result<JwtClaims, JwtError> {
    let mut parts = token.split('.');
    let header_part = parts.next().ok_or(JwtError::InvalidToken)?;
    let payload_part = parts.next().ok_or(JwtError::InvalidToken)?;
    let signature_part = parts.next().ok_or(JwtError::InvalidToken)?;
    if parts.next().is_some() {
        return Err(JwtError::InvalidToken);
    }

    let header_bytes = decode_base64url(header_part)?;
    let header: serde_json::Value =
        serde_json::from_slice(&header_bytes).map_err(|_| JwtError::InvalidToken)?;
    if header.get("alg").and_then(|value| value.as_str()) != Some("HS256")
        || header.get("typ").and_then(|value| value.as_str()) != Some("JWT")
    {
        return Err(JwtError::InvalidToken);
    }

    let signature = decode_base64url(signature_part)?;
    let signing_input = format!("{header_part}.{payload_part}");
    let mut mac =
        HmacSha256::new_from_slice(&JWT_KEY).map_err(|_| JwtError::InvalidToken)?;
    mac.update(signing_input.as_bytes());
    let expected = mac.finalize().into_bytes();
    if signature.len() != expected.len() || !constant_time_eq(&signature, &expected) {
        return Err(JwtError::InvalidToken);
    }

    let payload_bytes = decode_base64url(payload_part)?;
    let payload: serde_json::Value =
        serde_json::from_slice(&payload_bytes).map_err(|_| JwtError::InvalidToken)?;

    let subject = payload
        .get("sub")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .ok_or(JwtError::InvalidToken)?;
    let user_id = Uuid::parse_str(subject).map_err(|_| JwtError::InvalidToken)?;

    let expires_at = payload
        .get("exp")
        .and_then(|value| value.as_i64())
        .filter(|value| *value != 0)
        .ok_or(JwtError::InvalidToken)?;
    if OffsetDateTime::now_utc().unix_timestamp() >= expires_at {
        return Err(JwtError::InvalidToken);
    }

    let global_role = payload
        .get("role")
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    Ok(JwtClaims {
        user_id,
        global_role,
    })
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left_byte, right_byte) in left.iter().zip(right.iter()) {
        difference |= left_byte ^ right_byte;
    }
    difference == 0
}

fn decode_base64url(input: &str) -> Result<Vec<u8>, JwtError> {
    if input.len() % 4 == 1 || input.bytes().any(|byte| byte == b'=') {
        return Err(JwtError::InvalidToken);
    }

    let mut output = Vec::with_capacity(input.len() * 3 / 4);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;

    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return Err(JwtError::InvalidToken),
        };

        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push(((buffer >> bits) & 0xFF) as u8);
            buffer &= if bits == 0 { 0 } else { (1 << bits) - 1 };
        }
    }

    if bits >= 6 || buffer != 0 {
        return Err(JwtError::InvalidToken);
    }

    Ok(output)
}
