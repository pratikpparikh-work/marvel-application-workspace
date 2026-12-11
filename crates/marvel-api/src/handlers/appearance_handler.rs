use laravel::container::Inject;
use laravel::http::{Created, Json, Query};
use laravel::routing::Params;

use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{CreateAppearanceRequest, UpdateAppearanceRequest};
use marvel_core::Id;

#[laravel::query]
#[derive(Default)]
pub struct AppearanceListQuery {
    #[serde(default)]
    page: u64,
    #[default = 20]
    limit: u64,
}

impl AppearanceListQuery {
    pub fn page(&self) -> u64 {
        if self.page > 0 { self.page } else { 1 }
    }

    pub fn limit(&self) -> u64 {
        let limit = if self.limit > 0 { self.limit } else { 20 };
        limit.min(100)
    }
}

pub async fn list_by_character(
    state: Inject<AppState>,
    Params(character_id): Params<Id>,
    Query(params): Query<AppearanceListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .appearance_service
        .list_by_character(&character_id, params.page(), params.limit())
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn get(
    state: Inject<AppState>,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .appearance_service
        .get_by_id(&id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn create(
    state: Inject<AppState>,
    Params(character_id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Created<serde_json::Value>, laravel::Error> {
    let req: CreateAppearanceRequest = decode_body(body)?;
    let response = state
        .appearance_service
        .create(&character_id, &req)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Created(json))
}

pub async fn update(
    state: Inject<AppState>,
    Params(id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: UpdateAppearanceRequest = decode_body(body)?;
    let response = state
        .appearance_service
        .update(&id, &req)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn delete(
    state: Inject<AppState>,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    state
        .appearance_service
        .delete(&id)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
