use laravel::container::Inject;
use laravel::http::{Created, Json, Query};
use laravel::routing::Params;

use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{CreatePowerRequest, UpdatePowerRequest};
use marvel_core::Id;

#[laravel::query]
#[derive(Default)]
pub struct PowerListQuery {
    #[serde(default)]
    page: u64,
    #[default = 20]
    limit: u64,
    category: Option<String>,
}

impl PowerListQuery {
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
    Query(params): Query<PowerListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .power_service
        .list(params.page(), params.limit(), params.category.as_deref())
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
        .power_service
        .get_by_id(&id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn create(
    state: Inject<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Created<serde_json::Value>, laravel::Error> {
    let req: CreatePowerRequest = decode_body(body)?;
    let response = state.power_service.create(&req).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Created(json))
}

pub async fn update(
    state: Inject<AppState>,
    Params(id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: UpdatePowerRequest = decode_body(body)?;
    let response = state
        .power_service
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
    state.power_service.delete(&id).await.map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
