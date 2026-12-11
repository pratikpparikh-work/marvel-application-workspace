use laravel::container::Inject;
use laravel::http::{Created, Json, Query};
use laravel::routing::Params;

use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{CreateTeamRequest, UpdateTeamRequest};
use marvel_core::Id;

#[laravel::query]
#[derive(Default)]
pub struct TeamListQuery {
    #[serde(default)]
    page: u64,
    #[default = 20]
    limit: u64,
    search: Option<String>,
}

impl TeamListQuery {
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
    Query(params): Query<TeamListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .team_service
        .list(params.page(), params.limit(), params.search.as_deref())
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn get(
    state: Inject<AppState>,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state.team_service.get_by_id(&id).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn create(
    state: Inject<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Created<serde_json::Value>, laravel::Error> {
    let req: CreateTeamRequest = decode_body(body)?;
    let response = state.team_service.create(&req).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Created(json))
}

pub async fn update(
    state: Inject<AppState>,
    Params(id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: UpdateTeamRequest = decode_body(body)?;
    let response = state
        .team_service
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
    state.team_service.delete(&id).await.map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}
