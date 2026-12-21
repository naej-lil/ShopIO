use axum::{Router, http::HeaderValue, routing::get};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{controllers::health_controller, error::AppError, state::AppState};

/// Construye el router completo. Las rutas nuevas se registran aquí y solo aquí.
pub fn app(state: AppState) -> Router {
    let cors = state.cors_origin.parse::<HeaderValue>().map_or_else(
        |_| CorsLayer::new(),
        |origin| CorsLayer::new().allow_origin(origin),
    );

    let api = Router::new()
        .route("/health", get(health_controller::show))
        .fallback(|| async { AppError::NotFound });

    Router::new()
        .nest("/api", api)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
