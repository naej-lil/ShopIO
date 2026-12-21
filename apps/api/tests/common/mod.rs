#![allow(dead_code)]

use api::{app, state::AppState};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub async fn send(
    pool: &PgPool,
    method: Method,
    uri: &str,
    body: Option<Value>,
    token: Option<&str>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = match body {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    let response = app(AppState::from_pool(pool.clone()))
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, json)
}

pub async fn get(pool: &PgPool, uri: &str) -> (StatusCode, Value) {
    send(pool, Method::GET, uri, None, None).await
}

pub async fn post(pool: &PgPool, uri: &str, body: Value) -> (StatusCode, Value) {
    send(pool, Method::POST, uri, Some(body), None).await
}

/// Registra un usuario y devuelve su sesión.
pub async fn register(pool: &PgPool, email: &str) -> Value {
    let (status, session) = post(
        pool,
        "/api/auth/register",
        serde_json::json!({ "name": "Ana", "email": email, "password": "patatas123" }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{session}");
    session
}
