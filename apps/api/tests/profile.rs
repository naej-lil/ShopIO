//! Spec usuarios/perfil-y-preferencias — CA1–CA5.
mod common;

use axum::http::{Method, StatusCode};
use common::{register, send};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn new_user_has_default_profile_and_can_update_it(pool: PgPool) {
    let session = register(&pool, "ana@ejemplo.es").await;
    let token = session["access_token"].as_str().unwrap();

    let (status, me) = send(&pool, Method::GET, "/api/me", None, Some(token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["user"]["email"], "ana@ejemplo.es");
    assert_eq!(me["profile"]["household_size"], 2);
    assert_eq!(me["profile"]["meals"], json!(["comida", "cena"]));

    let profile = json!({
        "household_size": 4, "postal_code": "28001", "preferred_store": "dia",
        "meals": ["desayuno", "comida", "cena"], "diets": ["vegetariana"],
        "allergens": ["gluten"], "excluded_products": ["berenjena"]
    });
    let (status, saved) = send(
        &pool,
        Method::PUT,
        "/api/me/profile",
        Some(profile.clone()),
        Some(token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let (_, me) = send(&pool, Method::GET, "/api/me", None, Some(token)).await;
    assert_eq!(me["profile"], profile);
}

#[sqlx::test]
async fn invalid_profile_is_422(pool: PgPool) {
    let session = register(&pool, "ana@ejemplo.es").await;
    let token = session["access_token"].as_str().unwrap();
    for bad in [
        json!({ "household_size": 0, "postal_code": "", "preferred_store": "", "meals": ["comida"], "diets": [], "allergens": [], "excluded_products": [] }),
        json!({ "household_size": 2, "postal_code": "2800", "preferred_store": "", "meals": ["comida"], "diets": [], "allergens": [], "excluded_products": [] }),
        json!({ "household_size": 2, "postal_code": "", "preferred_store": "lidl", "meals": ["comida"], "diets": [], "allergens": [], "excluded_products": [] }),
        json!({ "household_size": 2, "postal_code": "", "preferred_store": "", "meals": [], "diets": [], "allergens": [], "excluded_products": [] }),
    ] {
        let (status, body) = send(
            &pool,
            Method::PUT,
            "/api/me/profile",
            Some(bad),
            Some(token),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
}

#[sqlx::test]
async fn saves_and_lists_plans_only_for_owner(pool: PgPool) {
    let ana = register(&pool, "ana@ejemplo.es").await;
    let luis = register(&pool, "luis@ejemplo.es").await;
    let ana_token = ana["access_token"].as_str().unwrap();
    let luis_token = luis["access_token"].as_str().unwrap();
    let request = json!({
        "budget_min_cents": 0, "budget_max_cents": 5000, "people": 2, "days": 3,
        "meals": ["comida"], "diets": [], "allergens": [], "excluded_products": [],
        "store_mode": "multi", "store": null
    });

    let (status, saved) = send(
        &pool,
        Method::POST,
        "/api/me/plans",
        Some(json!({ "name": "Semana 1", "request": request })),
        Some(ana_token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{saved}");
    assert_eq!(saved["name"], "Semana 1");
    assert_eq!(saved["plan"]["days"].as_array().unwrap().len(), 3);

    let (_, list) = send(&pool, Method::GET, "/api/me/plans", None, Some(ana_token)).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    let id = saved["id"].as_str().unwrap();

    let (own, _) = send(
        &pool,
        Method::GET,
        &format!("/api/me/plans/{id}"),
        None,
        Some(ana_token),
    )
    .await;
    assert_eq!(own, StatusCode::OK);
    let (other, _) = send(
        &pool,
        Method::GET,
        &format!("/api/me/plans/{id}"),
        None,
        Some(luis_token),
    )
    .await;
    assert_eq!(other, StatusCode::NOT_FOUND);
    let (_, luis_list) = send(&pool, Method::GET, "/api/me/plans", None, Some(luis_token)).await;
    assert_eq!(luis_list.as_array().unwrap().len(), 0);
}
