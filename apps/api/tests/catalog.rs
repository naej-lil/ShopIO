//! Spec catalogo/productos-y-precios — CA1, CA2, CA4.
mod common;

use axum::http::StatusCode;
use common::get;
use sqlx::PgPool;

#[sqlx::test]
async fn lists_the_three_mvp_stores(pool: PgPool) {
    let (status, body) = get(&pool, "/api/stores").await;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["mercadona", "carrefour", "dia"]);
    assert_eq!(body[0]["name"], "Mercadona");
}

#[sqlx::test]
async fn lists_categories_in_order_with_icon(pool: PgPool) {
    let (status, body) = get(&pool, "/api/categories").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["id"], "frutas-verduras");
    assert_eq!(body[0]["icon"], "carrot");
}

#[sqlx::test]
async fn reports_demo_prices(pool: PgPool) {
    let (status, body) = get(&pool, "/api/catalog/info").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["demo"], true);
}
