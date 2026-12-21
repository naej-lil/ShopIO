//! Spec usuarios/cuenta — CA1–CA8.
mod common;

use axum::http::{Method, StatusCode};
use common::{get, post, register, send};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn register_normalizes_email_and_returns_session(pool: PgPool) {
    let session = register(&pool, "  Ana@Ejemplo.ES ").await;
    assert_eq!(session["user"]["email"], "ana@ejemplo.es");
    assert_eq!(session["user"]["name"], "Ana");
    assert!(session["access_token"].is_string());
    assert!(session["refresh_token"].is_string());
    let stored: String = sqlx::query_scalar("SELECT password_hash FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(stored.starts_with("$argon2id$"));
}

#[sqlx::test]
async fn register_validates_input(pool: PgPool) {
    for body in [
        json!({ "name": "Ana", "email": "no-es-email", "password": "patatas123" }),
        json!({ "name": "Ana", "email": "a@b.es", "password": "corta" }),
        json!({ "name": "", "email": "a@b.es", "password": "patatas123" }),
    ] {
        let (status, res) = post(&pool, "/api/auth/register", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{res}");
    }
}

#[sqlx::test]
async fn duplicate_email_is_conflict(pool: PgPool) {
    register(&pool, "ana@ejemplo.es").await;
    let (status, body) = post(
        &pool,
        "/api/auth/register",
        json!({ "name": "Otra", "email": "ANA@ejemplo.es", "password": "patatas123" }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "conflict");
}

#[sqlx::test]
async fn login_with_same_error_for_unknown_email_or_wrong_password(pool: PgPool) {
    register(&pool, "ana@ejemplo.es").await;
    let (ok, session) = post(
        &pool,
        "/api/auth/login",
        json!({ "email": "ana@ejemplo.es", "password": "patatas123" }),
    )
    .await;
    assert_eq!(ok, StatusCode::OK);
    assert!(session["access_token"].is_string());

    let (s1, b1) = post(
        &pool,
        "/api/auth/login",
        json!({ "email": "ana@ejemplo.es", "password": "mal" }),
    )
    .await;
    let (s2, b2) = post(
        &pool,
        "/api/auth/login",
        json!({ "email": "nadie@ejemplo.es", "password": "mal" }),
    )
    .await;
    assert_eq!(
        (s1, s2),
        (StatusCode::UNAUTHORIZED, StatusCode::UNAUTHORIZED)
    );
    assert_eq!(b1["message"], b2["message"]);
}

#[sqlx::test]
async fn refresh_tokens_rotate_and_are_single_use(pool: PgPool) {
    let session = register(&pool, "ana@ejemplo.es").await;
    let old = session["refresh_token"].as_str().unwrap();
    let (status, renewed) = post(&pool, "/api/auth/refresh", json!({ "refresh_token": old })).await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(renewed["refresh_token"], session["refresh_token"]);
    let (reuse, _) = post(&pool, "/api/auth/refresh", json!({ "refresh_token": old })).await;
    assert_eq!(reuse, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn logout_revokes_refresh_token(pool: PgPool) {
    let session = register(&pool, "ana@ejemplo.es").await;
    let token = session["refresh_token"].clone();
    let (status, _) = post(&pool, "/api/auth/logout", json!({ "refresh_token": token })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (after, _) = post(
        &pool,
        "/api/auth/refresh",
        json!({ "refresh_token": token }),
    )
    .await;
    assert_eq!(after, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn protected_routes_require_valid_token(pool: PgPool) {
    let (none, _) = get(&pool, "/api/me").await;
    assert_eq!(none, StatusCode::UNAUTHORIZED);
    let (bad, body) = send(&pool, Method::GET, "/api/me", None, Some("token-falso")).await;
    assert_eq!(bad, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "unauthorized");
}
