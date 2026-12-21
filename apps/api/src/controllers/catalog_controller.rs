use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
};
use serde::Deserialize;

use crate::{
    error::{AppError, AppResult},
    models::{
        catalog::{self, Catalog},
        comparison::{self, SearchFilters},
    },
    state::AppState,
    views::catalog_view::{CatalogInfoView, CategoryView, ProductComparisonView, StoreView},
};

/// `GET /api/stores`
pub async fn stores(State(state): State<AppState>) -> AppResult<Json<Vec<StoreView>>> {
    let catalog = Catalog::load(&state.db).await?;
    Ok(Json(catalog.stores.iter().map(StoreView::from).collect()))
}

/// `GET /api/categories`
pub async fn categories(State(state): State<AppState>) -> AppResult<Json<Vec<CategoryView>>> {
    let catalog = Catalog::load(&state.db).await?;
    Ok(Json(
        catalog.categories.iter().map(CategoryView::from).collect(),
    ))
}

/// `GET /api/catalog/info`
pub async fn info(State(state): State<AppState>) -> AppResult<Json<CatalogInfoView>> {
    Ok(Json(CatalogInfoView {
        demo: catalog::is_demo(&state.db).await?,
    }))
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    q: Option<String>,
    category: Option<String>,
    store: Option<String>,
    min_price: Option<i32>,
    max_price: Option<i32>,
}

/// `GET /api/products`
pub async fn search(
    State(state): State<AppState>,
    query: Result<Query<SearchQuery>, QueryRejection>,
) -> AppResult<Json<Vec<ProductComparisonView>>> {
    let Query(query) = query?;
    if let (Some(min), Some(max)) = (query.min_price, query.max_price)
        && min > max
    {
        return Err(AppError::Validation(
            "El precio mínimo no puede ser mayor que el máximo".into(),
        ));
    }
    let empty_to_none = |v: Option<String>| v.filter(|s| !s.trim().is_empty());
    let filters = SearchFilters {
        q: empty_to_none(query.q),
        category: empty_to_none(query.category),
        store: empty_to_none(query.store),
        min_price: query.min_price,
        max_price: query.max_price,
    };
    let catalog = Catalog::load(&state.db).await?;
    Ok(Json(
        comparison::search(&catalog, &filters)
            .iter()
            .map(ProductComparisonView::from)
            .collect(),
    ))
}
