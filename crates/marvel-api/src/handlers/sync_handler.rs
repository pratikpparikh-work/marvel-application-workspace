use laravel::container::Inject;
use laravel::http::{Json, Query};
use laravel::routing::Params;

use crate::extractors::AuthUser;
use crate::handlers::error::api_error;
use crate::state::AppState;

#[laravel::query]
pub struct SearchQuery {
    q: String,
}

pub async fn sync_single(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(api_id): Params<String>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .sync_service
        .sync_character_by_id(&api_id)
        .await
        .map_err(api_error)?;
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

    let results = state
        .sync_service
        .search_and_sync(&query)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::to_value(results)?))
}
