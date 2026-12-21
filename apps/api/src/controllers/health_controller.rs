use axum::Json;

use crate::{models::health::Health, views::health_view::HealthView};

/// `GET /api/health`
pub async fn show() -> Json<HealthView> {
    Json(Health::current().into())
}
