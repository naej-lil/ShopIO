use serde::Serialize;
use ts_rs::TS;

use crate::models::health::{Health, HealthStatus};

#[derive(Debug, Serialize, TS)]
#[ts(export)]
pub struct HealthView {
    pub status: String,
    pub version: String,
}

impl From<Health> for HealthView {
    fn from(health: Health) -> Self {
        Self {
            status: match health.status {
                HealthStatus::Ok => "ok".into(),
            },
            version: health.version.into(),
        }
    }
}
