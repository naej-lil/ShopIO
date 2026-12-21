use axum::{
    Json,
    extract::{FromRequestParts, State, rejection::JsonRejection},
    http::{StatusCode, header, request::Parts},
};
use uuid::Uuid;

use crate::{
    error::{AppError, AppResult},
    models::{auth, user},
    state::AppState,
    views::user_view::{LoginRequest, RefreshRequest, RegisterRequest, SessionView, UserView},
};

/// Usuario autenticado (CA8). Úsalo como argumento en rutas protegidas.
pub struct AuthUser(pub Uuid);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let unauthorized = || AppError::Unauthorized("Tienes que iniciar sesión".into());
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(unauthorized);
        let result = token.and_then(|token| {
            auth::verify_access_token(token, &state.jwt_secret)
                .map(AuthUser)
                .ok_or_else(unauthorized)
        });
        std::future::ready(result)
    }
}

async fn session(state: &AppState, user: &user::User) -> AppResult<SessionView> {
    Ok(SessionView {
        access_token: auth::issue_access_token(user.id, &state.jwt_secret),
        refresh_token: user::issue_refresh_token(&state.db, user.id).await?,
        user: UserView::from(user),
    })
}

/// `POST /api/auth/register`
pub async fn register(
    State(state): State<AppState>,
    payload: Result<Json<RegisterRequest>, JsonRejection>,
) -> AppResult<(StatusCode, Json<SessionView>)> {
    let Json(body) = payload?;
    let email = user::normalize_email(&body.email);
    user::validate_registration(&body.name, &email, &body.password)?;
    let created = user::create(&state.db, &body.name, &email, &body.password).await?;
    Ok((StatusCode::CREATED, Json(session(&state, &created).await?)))
}

/// `POST /api/auth/login`
pub async fn login(
    State(state): State<AppState>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> AppResult<Json<SessionView>> {
    let Json(body) = payload?;
    let found = user::find_by_email(&state.db, &user::normalize_email(&body.email)).await?;
    match found {
        Some(u) if auth::verify_password(&body.password, &u.password_hash) => {
            Ok(Json(session(&state, &u).await?))
        }
        _ => Err(AppError::Unauthorized(
            "Email o contraseña incorrectos".into(),
        )),
    }
}

/// `POST /api/auth/refresh`
pub async fn refresh(
    State(state): State<AppState>,
    payload: Result<Json<RefreshRequest>, JsonRejection>,
) -> AppResult<Json<SessionView>> {
    let Json(body) = payload?;
    let expired = || AppError::Unauthorized("Tu sesión ha caducado. Vuelve a entrar.".into());
    let user_id = user::consume_refresh_token(&state.db, &body.refresh_token)
        .await?
        .ok_or_else(expired)?;
    let found = user::find_by_id(&state.db, user_id)
        .await?
        .ok_or_else(expired)?;
    Ok(Json(session(&state, &found).await?))
}

/// `POST /api/auth/logout`
pub async fn logout(
    State(state): State<AppState>,
    payload: Result<Json<RefreshRequest>, JsonRejection>,
) -> AppResult<StatusCode> {
    let Json(body) = payload?;
    user::consume_refresh_token(&state.db, &body.refresh_token).await?;
    Ok(StatusCode::NO_CONTENT)
}
