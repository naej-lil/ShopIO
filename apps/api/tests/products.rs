//! Spec comparador/busqueda — CA1, CA2, CA4 (HTTP).
mod common;

use axum::http::StatusCode;
use common::get;
use sqlx::PgPool;

#[sqlx::test]
async fn searches_and_compares_offers(pool: PgPool) {
    let (status, body) = get(&pool, "/api/products?q=PLATANO").await;
    assert_eq!(status, StatusCode::OK);
    let products = body.as_array().unwrap();
    assert_eq!(products.len(), 1);
    assert_eq!(products[0]["id"], "platano");
    let offers = products[0]["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 3);
    assert_eq!(offers[0]["is_cheapest"], true);
    let unit_prices: Vec<i64> = offers
        .iter()
        .map(|o| o["unit_price_cents"].as_i64().unwrap())
        .collect();
    assert!(unit_prices.windows(2).all(|w| w[0] <= w[1]));
}

#[sqlx::test]
async fn filters_by_price_range(pool: PgPool) {
    let (status, body) = get(&pool, "/api/products?max_price=60").await;
    assert_eq!(status, StatusCode::OK);
    for p in body.as_array().unwrap() {
        assert!(
            p["offers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["price_cents"].as_i64().unwrap() <= 60)
        );
    }
}

#[sqlx::test]
async fn rejects_inverted_price_range(pool: PgPool) {
    let (status, body) = get(&pool, "/api/products?min_price=500&max_price=100").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"], "validation");
}
