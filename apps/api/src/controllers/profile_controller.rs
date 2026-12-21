use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use uuid::Uuid;

use crate::{
    controllers::{auth_controller::AuthUser, plan_controller},
    error::{AppError, AppResult},
    models::{catalog::Catalog, user},
    state::AppState,
    views::user_view::{MeView, ProfileView, SavePlanRequest, SavedPlanView, UserView},
};

fn corrupted(e: &serde_json::Error) -> AppError {
    tracing::error!(error = %e, "plan guardado ilegible");
    AppError::NotFound
}

/// `GET /api/me`
pub async fn me(State(state): State<AppState>, AuthUser(id): AuthUser) -> AppResult<Json<MeView>> {
    let found = user::find_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Tienes que iniciar sesión".into()))?;
    Ok(Json(MeView {
        user: UserView::from(&found),
        profile: user::profile(&state.db, id).await?.into(),
    }))
}

/// `PUT /api/me/profile`
pub async fn update_profile(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
    payload: Result<Json<ProfileView>, JsonRejection>,
) -> AppResult<Json<ProfileView>> {
    let Json(body) = payload?;
    let profile: user::Profile = body.into();
    user::validate_profile(&profile, &Catalog::load(&state.db).await?)?;
    user::update_profile(&state.db, id, &profile).await?;
    Ok(Json(profile.into()))
}

/// `POST /api/me/plans` — CA3: el plan se recalcula en el servidor.
pub async fn save_plan(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
    payload: Result<Json<SavePlanRequest>, JsonRejection>,
) -> AppResult<(StatusCode, Json<SavedPlanView>)> {
    let Json(body) = payload?;
    let name = body.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::Validation(
            "Ponle un nombre al plan (máximo 80 caracteres)".into(),
        ));
    }
    let plan = plan_controller::compute(&state, &body.request).await?;
    let request_json = serde_json::to_value(&body.request).map_err(|e| corrupted(&e))?;
    let plan_json = serde_json::to_value(&plan).map_err(|e| corrupted(&e))?;
    let saved = user::save_plan(&state.db, id, name, &request_json, &plan_json).await?;
    Ok((
        StatusCode::CREATED,
        Json(SavedPlanView::try_from(saved).map_err(|e| corrupted(&e))?),
    ))
}

/// `GET /api/me/plans`
pub async fn list_plans(
    State(state): State<AppState>,
    AuthUser(id): AuthUser,
) -> AppResult<Json<Vec<SavedPlanView>>> {
    Ok(Json(
        user::list_plans(&state.db, id)
            .await?
            .into_iter()
            .filter_map(|p| SavedPlanView::try_from(p).ok())
            .collect(),
    ))
}

/// `GET /api/me/plans/{id}`
pub async fn show_plan(
    State(state): State<AppState>,
    AuthUser(user_id): AuthUser,
    Path(plan_id): Path<Uuid>,
) -> AppResult<Json<SavedPlanView>> {
    let saved = user::find_plan(&state.db, user_id, plan_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(
        SavedPlanView::try_from(saved).map_err(|e| corrupted(&e))?,
    ))
}
