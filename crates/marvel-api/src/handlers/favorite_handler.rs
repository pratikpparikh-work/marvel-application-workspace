use laravel::container::Inject;
use laravel::http::{Json, Query};
use laravel::routing::Params;

use crate::extractors::AuthUser;
use crate::handlers::error::api_error;
use crate::state::AppState;

use marvel_application::FavoriteResponse;
use marvel_core::Id;

#[laravel::query]
#[derive(Default)]
pub struct FavoriteListQuery {
    #[serde(default)]
    page: u64,
    #[default = 20]
    limit: u64,
}

impl FavoriteListQuery {
    pub fn page(&self) -> u64 {
        if self.page > 0 { self.page } else { 1 }
    }

    pub fn limit(&self) -> u64 {
        let limit = if self.limit > 0 { self.limit } else { 20 };
        limit.min(100)
    }
}

pub async fn list(
    state: Inject<AppState>,
    user: AuthUser,
    Query(params): Query<FavoriteListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .favorite_service
        .list_by_user(&user.id, params.page(), params.limit())
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn add(
    state: Inject<AppState>,
    user: AuthUser,
    Params(character_id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let favorite = state
        .favorite_service
        .add(&user.id, &character_id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(FavoriteResponse::from(favorite))?;
    Ok(Json(json))
}

pub async fn remove(
    state: Inject<AppState>,
    user: AuthUser,
    Params(character_id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    state
        .favorite_service
        .remove(&user.id, &character_id)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
