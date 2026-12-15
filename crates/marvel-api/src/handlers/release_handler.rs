use std::time::Duration;

use laravel::container::Inject;
use laravel::http::{Json, Query};
use laravel::routing::Params;

use marvel_application::{Cache, ReleaseQueryParams};
use marvel_core::{AppError, Id};

use crate::handlers::error::api_error;
use crate::state::AppState;

pub const CACHE_PREFIX: &str = "releases:";
const CACHE_TTL: Duration = Duration::from_secs(300);

#[laravel::query]
#[derive(Default)]
pub struct ReleaseQuery {
    start: Option<String>,
    end: Option<String>,
    kind: Option<String>,
    variants: Option<String>,
    q: Option<String>,
    character_id: Option<String>,
}

pub fn parse_bool(field: &str, value: Option<&str>) -> Result<Option<bool>, AppError> {
    match value.map(|v| v.trim().to_ascii_lowercase()) {
        None => Ok(None),
        Some(v) if v.is_empty() => Ok(None),
        Some(v) if matches!(v.as_str(), "true" | "1" | "yes" | "on") => Ok(Some(true)),
        Some(v) if matches!(v.as_str(), "false" | "0" | "no" | "off") => Ok(Some(false)),
        Some(_) => Err(AppError::validation_detailed(
            "invalid release query",
            vec![marvel_core::ErrorDetail {
                field: field.to_string(),
                message: "must be true or false".to_string(),
            }],
        )),
    }
}

impl ReleaseQuery {
    fn to_params(&self) -> Result<ReleaseQueryParams, AppError> {
        Ok(ReleaseQueryParams {
            start: self.start.clone(),
            end: self.end.clone(),
            kind: self.kind.clone(),
            variants: parse_bool("variants", self.variants.as_deref())?,
            q: self.q.clone(),
            character_id: self.character_id.clone(),
        })
    }
}

pub fn ensure_enabled(state: &AppState) -> Result<(), laravel::Error> {
    if state.config.releases.enabled {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}

fn cache_key(kind: &str, params: &ReleaseQueryParams) -> String {
    format!(
        "{}{}:{}|{}|{}|{}|{}|{}",
        CACHE_PREFIX,
        kind,
        params.start.as_deref().unwrap_or(""),
        params.end.as_deref().unwrap_or(""),
        params.kind.as_deref().unwrap_or("all"),
        params.variants.unwrap_or(false),
        params.q.as_deref().unwrap_or(""),
        params.character_id.as_deref().unwrap_or("")
    )
}

pub async fn invalidate_cache(state: &AppState) {
    if let Err(e) = state.cache.clear_pattern(CACHE_PREFIX).await {
        tracing::warn!(error = %e, "failed to clear release cache");
    }
}

pub async fn list(
    state: Inject<AppState>,
    Query(query): Query<ReleaseQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    let params = query.to_params().map_err(api_error)?;
    let key = cache_key("list", &params);
    if let Some(cached) = state.cache.get::<serde_json::Value>(&key).await {
        return Ok(Json(cached));
    }
    let response = state
        .release_service
        .list(&params)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    let _ = state.cache.set(&key, &json, CACHE_TTL).await;
    Ok(Json(json))
}

pub async fn summary(
    state: Inject<AppState>,
    Query(query): Query<ReleaseQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    let params = query.to_params().map_err(api_error)?;
    let key = cache_key("summary", &params);
    if let Some(cached) = state.cache.get::<serde_json::Value>(&key).await {
        return Ok(Json(cached));
    }
    let response = state
        .release_service
        .summary(&params)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    let _ = state.cache.set(&key, &json, CACHE_TTL).await;
    Ok(Json(json))
}

pub async fn get(
    state: Inject<AppState>,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    let response = state.release_service.get(&id).await.map_err(api_error)?;
    Ok(Json(serde_json::to_value(response)?))
}

pub async fn list_by_character(
    state: Inject<AppState>,
    Params(character_id): Params<Id>,
    Query(query): Query<ReleaseQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    let params = query.to_params().map_err(api_error)?;
    let response = state
        .release_service
        .list_for_character(&character_id, &params)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::to_value(response)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bool_accepts_common_spellings() {
        assert_eq!(parse_bool("v", Some("true")).unwrap(), Some(true));
        assert_eq!(parse_bool("v", Some("0")).unwrap(), Some(false));
        assert_eq!(parse_bool("v", None).unwrap(), None);
        assert!(parse_bool("v", Some("maybe")).is_err());
    }

    #[test]
    fn cache_key_includes_every_filter() {
        let a = ReleaseQueryParams {
            start: Some("2026-12-13".into()),
            end: Some("2026-12-19".into()),
            ..Default::default()
        };
        let mut b = a.clone();
        b.variants = Some(true);
        assert_ne!(cache_key("list", &a), cache_key("list", &b));
        assert!(cache_key("list", &a).starts_with(CACHE_PREFIX));
    }
}
