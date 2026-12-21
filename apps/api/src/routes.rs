use axum::{
    Router,
    http::{HeaderValue, StatusCode},
    routing::{get, post, put},
};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    set_status::SetStatus,
    trace::TraceLayer,
};

use crate::{
    controllers::{
        auth_controller, catalog_controller, health_controller, plan_controller,
        profile_controller, recipe_controller,
    },
    error::AppError,
    state::AppState,
};

/// Construye el router completo. Las rutas nuevas se registran aquí y solo aquí.
pub fn app(state: AppState) -> Router {
    let cors = state.cors_origin.parse::<HeaderValue>().map_or_else(
        |_| CorsLayer::new(),
        |origin| {
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any)
        },
    );

    let api = Router::new()
        .route("/health", get(health_controller::show))
        .route("/stores", get(catalog_controller::stores))
        .route("/categories", get(catalog_controller::categories))
        .route("/catalog/info", get(catalog_controller::info))
        .route("/products", get(catalog_controller::search))
        .route("/recipes", get(recipe_controller::index))
        .route("/recipes/{slug}", get(recipe_controller::show))
        .route("/plans", post(plan_controller::create))
        .route("/auth/register", post(auth_controller::register))
        .route("/auth/login", post(auth_controller::login))
        .route("/auth/refresh", post(auth_controller::refresh))
        .route("/auth/logout", post(auth_controller::logout))
        .route("/me", get(profile_controller::me))
        .route("/me/profile", put(profile_controller::update_profile))
        .route(
            "/me/plans",
            get(profile_controller::list_plans).post(profile_controller::save_plan),
        )
        .route("/me/plans/{id}", get(profile_controller::show_plan))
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
