//! Spec recetas/recetario — CA1, CA2, CA6.
mod common;

use axum::http::StatusCode;
use common::get;
use sqlx::PgPool;

#[sqlx::test]
async fn lists_recipes_with_filters(pool: PgPool) {
    let (status, all) = get(&pool, "/api/recipes").await;
    assert_eq!(status, StatusCode::OK);
    assert!(all.as_array().unwrap().len() >= 20);

    let (_, desayunos) = get(&pool, "/api/recipes?meal=desayuno").await;
    for r in desayunos.as_array().unwrap() {
        assert!(
            r["meals"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m == "desayuno")
        );
    }

    let (_, veganas) = get(&pool, "/api/recipes?diet=vegana").await;
    let ids: Vec<&str> = veganas
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"garbanzos-con-espinacas"));
    assert!(!ids.contains(&"tortilla-de-patatas"));

    let (_, tortilla) = get(&pool, "/api/recipes?q=tortilla").await;
    assert!(tortilla.as_array().unwrap().iter().all(|r| {
        r["name"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("tortilla")
    }));
}

#[sqlx::test]
async fn shows_recipe_scaled_to_people(pool: PgPool) {
    let (status, r) = get(&pool, "/api/recipes/tortilla-de-patatas?people=2").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["people"], 2);
    let huevos = r["ingredients"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["product_id"] == "huevos")
        .unwrap();
    assert_eq!(huevos["quantity"], 3.0);
    assert!(r["estimated_cost_cents"].as_i64().unwrap() > 0);
    assert_eq!(r["license"], "CC BY 4.0");
    assert!(
        r["allergens"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "huevo")
    );
}

#[sqlx::test]
async fn unknown_recipe_is_404(pool: PgPool) {
    let (status, body) = get(&pool, "/api/recipes/no-existe").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "not_found");
}
