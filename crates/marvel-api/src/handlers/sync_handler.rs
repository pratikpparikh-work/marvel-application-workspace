use laravel::container::Inject;
use laravel::http::{Json, Query};
use laravel::routing::Params;

use marvel_application::EnrichOptions;
use marvel_core::AppError;

use crate::extractors::AuthUser;
use crate::handlers::error::api_error;
use crate::handlers::release_handler::{ensure_enabled, invalidate_cache, parse_bool};
use crate::state::AppState;

#[laravel::query]
#[derive(Default)]
pub struct SyncOptionsQuery {
    skip_releases: Option<String>,
}

#[laravel::query]
pub struct SearchQuery {
    q: String,
    skip_releases: Option<String>,
}

#[laravel::query]
#[derive(Default)]
pub struct MovieSyncQuery {
    imdb_id: Option<String>,
    force: Option<String>,
    delay_seconds: Option<u64>,
}

#[laravel::query]
#[derive(Default)]
pub struct ComicSyncQuery {
    start: Option<String>,
    end: Option<String>,
}

#[laravel::query]
#[derive(Default)]
pub struct DiscoverQuery {
    year: Option<i32>,
}

fn skip(state: &AppState, value: Option<&str>) -> Result<bool, laravel::Error> {
    let requested = parse_bool("skip_releases", value).map_err(api_error)?;
    Ok(requested.unwrap_or(false) || !state.config.releases.enabled)
}

pub fn require_admin(user: &AuthUser) -> Result<(), laravel::Error> {
    if user.is_admin() {
        Ok(())
    } else {
        Err(api_error(AppError::forbidden("admin role required")))
    }
}

pub async fn sync_single(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(api_id): Params<String>,
    Query(options): Query<SyncOptionsQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let skip_releases = skip(&state, options.skip_releases.as_deref())?;
    let response = state
        .sync_service
        .sync_character_by_id(&api_id, skip_releases)
        .await
        .map_err(api_error)?;
    if !skip_releases {
        invalidate_cache(&state).await;
    }
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn search(
    state: Inject<AppState>,
    _user: AuthUser,
    Query(params): Query<SearchQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let query = params.q.trim().to_string();
    if query.is_empty() {
        return Err(laravel::abort(400));
    }
    let skip_releases = skip(&state, params.skip_releases.as_deref())?;

    let results = state
        .sync_service
        .search_and_sync(&query, skip_releases)
        .await
        .map_err(api_error)?;
    if !skip_releases {
        invalidate_cache(&state).await;
    }
    Ok(Json(serde_json::to_value(results)?))
}

fn parse_date(field: &str, value: Option<&str>) -> Result<Option<chrono::NaiveDate>, AppError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) => chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| AppError::validation(format!("{} must be a YYYY-MM-DD date", field))),
    }
}

pub async fn sync_comics(
    state: Inject<AppState>,
    user: AuthUser,
    Query(params): Query<ComicSyncQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    require_admin(&user)?;
    let start = parse_date("start", params.start.as_deref()).map_err(api_error)?;
    let end = parse_date("end", params.end.as_deref()).map_err(api_error)?;
    let report = state
        .release_sync_service
        .sync_comics(start, end)
        .await
        .map_err(api_error)?;
    invalidate_cache(&state).await;
    Ok(Json(serde_json::to_value(report)?))
}

pub async fn release_status(
    state: Inject<AppState>,
    _user: AuthUser,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    let status = state
        .release_sync_service
        .status()
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::to_value(status)?))
}

pub async fn sync_movies(
    state: Inject<AppState>,
    user: AuthUser,
    Query(params): Query<MovieSyncQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    require_admin(&user)?;
    let options = EnrichOptions {
        imdb_id: params
            .imdb_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        force: parse_bool("force", params.force.as_deref())
            .map_err(api_error)?
            .unwrap_or(false),
        delay_seconds: params.delay_seconds.unwrap_or(0).min(10),
    };
    let report = state
        .release_sync_service
        .enrich_movies(&options)
        .await
        .map_err(api_error)?;
    invalidate_cache(&state).await;
    Ok(Json(serde_json::to_value(report)?))
}

pub async fn discover(
    state: Inject<AppState>,
    user: AuthUser,
    Query(params): Query<DiscoverQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    ensure_enabled(&state)?;
    require_admin(&user)?;
    let year = params
        .year
        .ok_or_else(|| api_error(AppError::validation("year is required")))?;
    if !(1900..=2100).contains(&year) {
        return Err(api_error(AppError::validation(
            "year must be between 1900 and 2100",
        )));
    }
    let candidates = state
        .release_sync_service
        .discover(year)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::to_value(candidates)?))
}
