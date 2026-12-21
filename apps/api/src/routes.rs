use axum::{
    Router,
    http::{HeaderValue, StatusCode},
    routing::get,
};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    set_status::SetStatus,
    trace::TraceLayer,
};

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

    let mut router = Router::new().nest("/api", api);

    // Producción: la misma API sirve la web estática de Astro (mismo origen, sin CORS).
    if let Some(dir) = &state.static_dir {
        let not_found = SetStatus::new(ServeFile::new(dir.join("404.html")), StatusCode::NOT_FOUND);
        router = router.fallback_service(ServeDir::new(dir).not_found_service(not_found));
    }

    router
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
