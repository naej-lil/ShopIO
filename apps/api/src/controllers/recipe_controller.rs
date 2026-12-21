use axum::{
    Json,
    extract::{Path, Query, State, rejection::QueryRejection},
};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    models::{
        catalog::Catalog,
        comparison::normalize,
        recipe::{self, Diet, Meal},
    },
    state::AppState,
    views::recipe_view::{RecipeDetailView, RecipeSummaryView},
};

#[derive(Debug, Deserialize)]
pub struct IndexQuery {
    q: Option<String>,
    meal: Option<String>,
    diet: Option<String>,
}

/// `GET /api/recipes`
pub async fn index(
    State(state): State<AppState>,
    query: Result<Query<IndexQuery>, QueryRejection>,
) -> AppResult<Json<Vec<RecipeSummaryView>>> {
    let Query(query) = query?;
    let meal = query
        .meal
        .as_deref()
        .filter(|m| !m.is_empty())
        .map(Meal::parse);
    let diet = query
        .diet
        .as_deref()
        .filter(|d| !d.is_empty())
        .map(Diet::parse);
    if matches!(meal, Some(None)) || matches!(diet, Some(None)) {
        return Err(AppError::Validation("Filtro no reconocido".into()));
    }
    let needle = query
        .q
        .as_deref()
        .map(normalize)
        .filter(|q| !q.trim().is_empty());
    let catalog = Catalog::load(&state.db).await?;
    let recipes = recipe::load_all(&state.db).await?;
    Ok(Json(
        recipes
            .iter()
            .filter(|r| meal.flatten().is_none_or(|m| r.meals.contains(&m)))
            .filter(|r| {
                diet.flatten()
                    .is_none_or(|d| r.diets(&catalog).contains(&d))
            })
            .filter(|r| {
                needle
                    .as_deref()
                    .is_none_or(|n| normalize(&r.name).contains(n.trim()))
            })
            .map(|r| RecipeSummaryView::build(r, &catalog))
            .collect(),
    ))
}

#[derive(Debug, Deserialize)]
pub struct ShowQuery {
    people: Option<u32>,
}

/// `GET /api/recipes/{slug}`
pub async fn show(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    query: Result<Query<ShowQuery>, QueryRejection>,
) -> AppResult<Json<RecipeDetailView>> {
    let Query(query) = query?;
    let catalog = Catalog::load(&state.db).await?;
    let recipes = recipe::load_all(&state.db).await?;
    let recipe = recipes
        .iter()
        .find(|r| r.id == slug)
        .ok_or(AppError::NotFound)?;
    let people = query
        .people
        .unwrap_or_else(|| u32::try_from(recipe.servings).unwrap_or(4))
        .clamp(1, 12);
    Ok(Json(RecipeDetailView::build(recipe, &catalog, people)))
}
