use axum::{
    Json,
    extract::rejection::{JsonRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::{models::planner::PlanError, views::error_view::ErrorView};

/// Errores de la aplicación. Cada variante se traduce a un `ErrorView` con su código HTTP.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("recurso no encontrado")]
    NotFound,
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Conflict(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
            Self::Unauthorized(_) => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::Database(e) => {
                tracing::error!(error = %e, "error de base de datos");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal")
            }
        };
        let message = if status.is_server_error() {
            "error interno".to_owned()
        } else {
            self.to_string()
        };
        (
            status,
            Json(ErrorView {
                error: code.into(),
                message,
            }),
        )
            .into_response()
    }
}

impl From<PlanError> for AppError {
    fn from(error: PlanError) -> Self {
        match error {
            PlanError::Invalid(message) => Self::Validation(message),
            PlanError::NoRecipes(meal) => Self::Validation(format!(
                "No hay recetas de {} que cumplan tus preferencias. Prueba a quitar alguna restricción.",
                meal.as_str()
            )),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        Self::Validation(format!("Datos no válidos: {}", rejection.body_text()))
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        Self::Validation(format!("Parámetros no válidos: {}", rejection.body_text()))
    }
}

pub type AppResult<T> = Result<T, AppError>;
