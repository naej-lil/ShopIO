//! Spec planificador/plan-semanal — CA1, CA10, CA11 (HTTP).
mod common;

use axum::http::StatusCode;
use common::post;
use serde_json::json;
use sqlx::PgPool;

fn request() -> serde_json::Value {
    json!({
        "budget_min_cents": 0, "budget_max_cents": 6000, "people": 2, "days": 7,
        "meals": ["comida", "cena"], "diets": [], "allergens": [], "excluded_products": [],
        "store_mode": "multi", "store": null
    })
}

#[sqlx::test]
async fn creates_a_week_plan(pool: PgPool) {
    let (status, plan) = post(&pool, "/api/plans", request()).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    let days = plan["days"].as_array().unwrap();
    assert_eq!(days.len(), 7);
    assert_eq!(days[0]["meals"].as_array().unwrap().len(), 2);
    assert!(plan["total_cents"].as_i64().unwrap() > 0);
    assert_eq!(plan["store_totals"].as_array().unwrap().len(), 3);
    assert_ne!(plan["items"].as_array().unwrap().len(), 0);
    assert!(
        plan["pantry"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["product_id"] == "sal")
    );
}

#[sqlx::test]
async fn single_store_plan(pool: PgPool) {
    let mut req = request();
    req["store_mode"] = json!("single");
    req["store"] = json!("dia");
    let (status, plan) = post(&pool, "/api/plans", req).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    assert!(
        plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["store_id"] == "dia")
    );
}

#[sqlx::test]
async fn invalid_request_is_422(pool: PgPool) {
    let mut req = request();
    req["people"] = json!(0);
    let (status, body) = post(&pool, "/api/plans", req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");
}

#[sqlx::test]
async fn impossible_restrictions_are_422_with_clear_message(pool: PgPool) {
    let mut req = request();
    req["meals"] = json!(["desayuno"]);
    // Todos los desayunos llevan gluten, leche o naranja
    req["allergens"] = json!(["gluten", "leche"]);
    req["excluded_products"] = json!(["naranja"]);
    let (status, body) = post(&pool, "/api/plans", req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body["message"].as_str().unwrap().contains("desayuno"));
}
