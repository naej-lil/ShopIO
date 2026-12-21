use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
};

use crate::{
    error::AppResult,
    models::{catalog::Catalog, planner, recipe},
    state::AppState,
    views::plan_view::{PlanRequestView, PlanView},
};

/// Calcula un plan en el servidor (también lo usa el guardado de planes).
///
/// # Errors
/// Validación o base de datos.
pub async fn compute(state: &AppState, request: &PlanRequestView) -> AppResult<PlanView> {
    let catalog = Catalog::load(&state.db).await?;
    let recipes = recipe::load_all(&state.db).await?;
    let plan = planner::plan(&request.into(), &catalog, &recipes)?;
    Ok(PlanView::build(&plan, request, &catalog, &recipes))
}

/// `POST /api/plans`
pub async fn create(
    State(state): State<AppState>,
    payload: Result<Json<PlanRequestView>, JsonRejection>,
) -> AppResult<Json<PlanView>> {
    let Json(request) = payload?;
    Ok(Json(compute(&state, &request).await?))
}
