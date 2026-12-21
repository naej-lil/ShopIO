//! Spec usuarios/cuenta: contraseñas (Argon2id), tokens de acceso (JWT) y de refresco.

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const ACCESS_TTL_MINUTES: i64 = 15;
pub const REFRESH_TTL_DAYS: i64 = 30;

/// CA5: hash Argon2id (parámetros por defecto de la librería).
///
/// # Panics
/// Solo si el generador de aleatorios del sistema falla.
#[must_use]
pub fn hash_password(password: &str) -> String {
    Argon2::default()
        .hash_password(password.as_bytes())
        .expect("hash de contraseña")
        .to_string()
}

#[must_use]
pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: i64,
}

/// CA6: token de acceso de 15 minutos.
///
/// # Panics
/// Nunca con una clave HMAC.
#[must_use]
pub fn issue_access_token(user_id: Uuid, secret: &str) -> String {
    issue_access_token_with_ttl(user_id, secret, Duration::minutes(ACCESS_TTL_MINUTES))
}

fn issue_access_token_with_ttl(user_id: Uuid, secret: &str, ttl: Duration) -> String {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: (Utc::now() + ttl).timestamp(),
    };
    let key = EncodingKey::from_secret(secret.as_bytes()).expect("clave HMAC");
    encode(&Header::default(), &claims, &key).expect("firma JWT")
}

/// Devuelve el usuario del token si es válido y no ha caducado (CA8).
#[must_use]
pub fn verify_access_token(token: &str, secret: &str) -> Option<Uuid> {
    let validation = Validation {
        leeway: 0,
        ..Validation::default()
    };
    let key = DecodingKey::from_secret(secret.as_bytes()).ok()?;
    decode::<Claims>(token, &key, &validation)
        .ok()
        .and_then(|data| Uuid::parse_str(&data.claims.sub).ok())
}

/// Token de refresco aleatorio (244 bits) y su hash SHA-256, que es lo único que se guarda.
#[must_use]
pub fn new_refresh_token() -> (String, String) {
    let raw = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let hash = hash_refresh_token(&raw);
    (raw, hash)
}

#[must_use]
pub fn hash_refresh_token(raw: &str) -> String {
    hex::encode(Sha256::digest(raw.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "secreto-de-pruebas-con-32-caracteres!!";

    #[test]
    fn passwords_are_hashed_with_argon2id_and_verified() {
        // CA5
        let hash = hash_password("patatas123");
        assert!(hash.starts_with("$argon2id$"));
        assert!(!hash.contains("patatas123"));
        assert!(verify_password("patatas123", &hash));
        assert!(!verify_password("otra", &hash));
        assert!(!verify_password("patatas123", "no-es-un-hash"));
    }

    #[test]
    fn access_tokens_roundtrip_and_reject_tampering_or_expiry() {
        // CA6, CA8
        let id = Uuid::new_v4();
        let token = issue_access_token(id, SECRET);
        assert_eq!(verify_access_token(&token, SECRET), Some(id));
        assert_eq!(
            verify_access_token(&token, "otro-secreto-distinto-de-32-caracteres"),
            None
        );
        assert_eq!(verify_access_token("basura", SECRET), None);
        let expired = issue_access_token_with_ttl(id, SECRET, Duration::seconds(-10));
        assert_eq!(verify_access_token(&expired, SECRET), None);
    }

    #[test]
    fn refresh_tokens_are_random_and_stored_hashed() {
        let (raw1, hash1) = new_refresh_token();
        let (raw2, _) = new_refresh_token();
        assert_ne!(raw1, raw2);
        assert_eq!(raw1.len(), 64);
        assert_eq!(hash1, hash_refresh_token(&raw1));
        assert_ne!(hash1, raw1);
    }
}
