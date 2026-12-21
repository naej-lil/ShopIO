use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::views::error_view::ErrorView;

/// Errores de la aplicación. Cada variante se traduce a un `ErrorView` con su código HTTP.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("recurso no encontrado")]
    NotFound,
    #[error("{0}")]
    Validation(String),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            Self::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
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

pub type AppResult<T> = Result<T, AppError>;
