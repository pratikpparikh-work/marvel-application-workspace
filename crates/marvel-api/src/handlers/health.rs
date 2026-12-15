use std::collections::HashMap;

use laravel::container::Inject;
use laravel::http::Json;
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
pub struct ReleaseHealth {
    enabled: bool,
    last_success: HashMap<String, chrono::DateTime<chrono::Utc>>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
    version: &'static str,
    releases: ReleaseHealth,
}

pub async fn health(state: Inject<AppState>) -> Json<HealthResponse> {
    let enabled = state.config.releases.enabled;
    let last_success = if enabled {
        match state.release_sync_service.status().await {
            Ok(status) => status.last_success,
            Err(e) => {
                tracing::warn!(error = %e, "release sync status unavailable for /health");
                HashMap::new()
            }
        }
    } else {
        HashMap::new()
    };
    Json(HealthResponse {
        status: "ok",
        version: "0.1.0",
        releases: ReleaseHealth {
            enabled,
            last_success,
        },
    })
}
