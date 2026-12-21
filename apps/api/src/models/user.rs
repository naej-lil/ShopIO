//! Specs usuarios/cuenta y usuarios/perfil-y-preferencias (acceso a datos y validación).

use chrono::{DateTime, Duration, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::{
        auth,
        catalog::Catalog,
        recipe::{Diet, Meal},
    },
};

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub password_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Profile {
    pub household_size: i32,
    pub postal_code: String,
    pub preferred_store: String,
    pub meals: Vec<String>,
    pub diets: Vec<String>,
    pub allergens: Vec<String>,
    pub excluded_products: Vec<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct SavedPlan {
    pub id: Uuid,
    pub name: String,
    pub plan: Value,
    pub created_at: DateTime<Utc>,
}

/// CA1: email en minúsculas y sin espacios.
#[must_use]
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// CA2 de usuarios/cuenta.
///
/// # Errors
/// `AppError::Validation` con el primer problema encontrado.
pub fn validate_registration(name: &str, email: &str, password: &str) -> AppResult<()> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(AppError::Validation(
            "Escribe tu nombre (máximo 60 caracteres)".into(),
        ));
    }
    let valid_email = email.split_once('@').is_some_and(|(user, domain)| {
        !user.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    }) && !email.contains(' ');
    if !valid_email {
        return Err(AppError::Validation("Escribe un email válido".into()));
    }
    if password.chars().count() < 8 {
        return Err(AppError::Validation(
            "La contraseña debe tener al menos 8 caracteres".into(),
        ));
    }
    Ok(())
}

/// CA2 de usuarios/perfil-y-preferencias.
///
/// # Errors
/// `AppError::Validation`.
pub fn validate_profile(profile: &Profile, catalog: &Catalog) -> AppResult<()> {
    let fail = |m: &str| Err(AppError::Validation(m.into()));
    if !(1..=12).contains(&profile.household_size) {
        return fail("Indica entre 1 y 12 personas en casa");
    }
    let valid_postal_code = profile.postal_code.is_empty()
        || (profile.postal_code.len() == 5
            && profile.postal_code.chars().all(|c| c.is_ascii_digit()));
    if !valid_postal_code {
        return fail("El código postal tiene 5 números");
    }
    if !profile.preferred_store.is_empty() && catalog.store(&profile.preferred_store).is_none() {
        return fail("Ese supermercado no existe");
    }
    if profile.meals.is_empty() || profile.meals.iter().any(|m| Meal::parse(m).is_none()) {
        return fail("Elige al menos una comida del día");
    }
    if profile.diets.iter().any(|d| Diet::parse(d).is_none()) {
        return fail("Dieta no reconocida");
    }
    if profile
        .excluded_products
        .iter()
        .any(|p| catalog.product(p).is_none())
    {
        return fail("Producto excluido no reconocido");
    }
    Ok(())
}

/// # Errors
/// `Conflict` si el email ya existe.
pub async fn create(db: &PgPool, name: &str, email: &str, password: &str) -> AppResult<User> {
    let hash = auth::hash_password(password);
    let result = sqlx::query_as::<_, User>(
        "INSERT INTO users (email, name, password_hash) VALUES ($1, $2, $3)
         RETURNING id, email, name, password_hash",
    )
    .bind(email)
    .bind(name.trim())
    .bind(hash)
    .fetch_one(db)
    .await;
    match result {
        Ok(user) => {
            sqlx::query("INSERT INTO profiles (user_id) VALUES ($1)")
                .bind(user.id)
                .execute(db)
                .await?;
            Ok(user)
        }
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(AppError::Conflict(
            "Ya existe una cuenta con ese email".into(),
        )),
        Err(e) => Err(e.into()),
    }
}

/// # Errors
/// Error de base de datos.
pub async fn find_by_email(db: &PgPool, email: &str) -> AppResult<Option<User>> {
    Ok(sqlx::query_as::<_, User>(
        "SELECT id, email, name, password_hash FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(db)
    .await?)
}

/// # Errors
/// Error de base de datos.
pub async fn find_by_id(db: &PgPool, id: Uuid) -> AppResult<Option<User>> {
    Ok(
        sqlx::query_as::<_, User>("SELECT id, email, name, password_hash FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(db)
            .await?,
    )
}

/// Emite y guarda (hasheado) un token de refresco. Devuelve el token en claro.
///
/// # Errors
/// Error de base de datos.
pub async fn issue_refresh_token(db: &PgPool, user_id: Uuid) -> AppResult<String> {
    let (raw, hash) = auth::new_refresh_token();
    sqlx::query("INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(hash)
        .bind(Utc::now() + Duration::days(auth::REFRESH_TTL_DAYS))
        .execute(db)
        .await?;
    Ok(raw)
}

/// CA6/CA7: marca el token como usado si es válido. Devuelve su usuario.
///
/// # Errors
/// Error de base de datos.
pub async fn consume_refresh_token(db: &PgPool, raw: &str) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar(
        "UPDATE refresh_tokens SET used_at = now()
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now()
         RETURNING user_id",
    )
    .bind(auth::hash_refresh_token(raw))
    .fetch_optional(db)
    .await?)
}

/// # Errors
/// Error de base de datos.
pub async fn profile(db: &PgPool, user_id: Uuid) -> AppResult<Profile> {
    Ok(sqlx::query_as::<_, Profile>(
        "SELECT household_size, postal_code, preferred_store, meals, diets, allergens, excluded_products
         FROM profiles WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(db)
    .await?)
}

/// # Errors
/// Error de base de datos.
pub async fn update_profile(db: &PgPool, user_id: Uuid, p: &Profile) -> AppResult<()> {
    sqlx::query(
        "UPDATE profiles SET household_size = $2, postal_code = $3, preferred_store = $4,
                meals = $5, diets = $6, allergens = $7, excluded_products = $8
         WHERE user_id = $1",
    )
    .bind(user_id)
    .bind(p.household_size)
    .bind(&p.postal_code)
    .bind(&p.preferred_store)
    .bind(&p.meals)
    .bind(&p.diets)
    .bind(&p.allergens)
    .bind(&p.excluded_products)
    .execute(db)
    .await?;
    Ok(())
}

/// # Errors
/// Error de base de datos.
pub async fn save_plan(
    db: &PgPool,
    user_id: Uuid,
    name: &str,
    request: &Value,
    plan: &Value,
) -> AppResult<SavedPlan> {
    Ok(sqlx::query_as::<_, SavedPlan>(
        "INSERT INTO saved_plans (user_id, name, request, plan) VALUES ($1, $2, $3, $4)
         RETURNING id, name, plan, created_at",
    )
    .bind(user_id)
    .bind(name)
    .bind(request)
    .bind(plan)
    .fetch_one(db)
    .await?)
}

/// # Errors
/// Error de base de datos.
pub async fn list_plans(db: &PgPool, user_id: Uuid) -> AppResult<Vec<SavedPlan>> {
    Ok(sqlx::query_as::<_, SavedPlan>(
        "SELECT id, name, plan, created_at FROM saved_plans WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(db)
    .await?)
}

/// CA4: solo los planes del propio usuario.
///
/// # Errors
/// Error de base de datos.
pub async fn find_plan(db: &PgPool, user_id: Uuid, id: Uuid) -> AppResult<Option<SavedPlan>> {
    Ok(sqlx::query_as::<_, SavedPlan>(
        "SELECT id, name, plan, created_at FROM saved_plans WHERE user_id = $1 AND id = $2",
    )
    .bind(user_id)
    .bind(id)
    .fetch_optional(db)
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_email() {
        assert_eq!(normalize_email("  Ana@Ejemplo.ES "), "ana@ejemplo.es");
    }

    #[test]
    fn validates_registration() {
        assert!(validate_registration("Ana", "ana@ejemplo.es", "patatas123").is_ok());
        assert!(validate_registration(" ", "ana@ejemplo.es", "patatas123").is_err());
        assert!(validate_registration("Ana", "ana@ejemplo", "patatas123").is_err());
        assert!(validate_registration("Ana", "@ejemplo.es", "patatas123").is_err());
        assert!(validate_registration("Ana", "ana@ejemplo.es", "1234567").is_err());
    }
}
