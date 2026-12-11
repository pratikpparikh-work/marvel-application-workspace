use laravel::container::Inject;
use laravel::http::{Created, Json, Query};
use laravel::routing::Params;

use crate::extractors::AuthUser;
use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{AddRosterCharacterRequest, CreateRosterRequest, UpdateRosterRequest};
use marvel_core::Id;

#[laravel::query]
#[derive(Default)]
pub struct RosterListQuery {
    #[serde(default)]
    page: u64,
    #[default = 20]
    limit: u64,
}

impl RosterListQuery {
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
    Query(params): Query<RosterListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .roster_service
        .list_by_user(&user.id, params.page(), params.limit())
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn get(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .roster_service
        .get_by_id(&id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn create(
    state: Inject<AppState>,
    user: AuthUser,
    Json(body): Json<serde_json::Value>,
) -> Result<Created<serde_json::Value>, laravel::Error> {
    let req: CreateRosterRequest = decode_body(body)?;
    let response = state
        .roster_service
        .create(&user.id, &req)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Created(json))
}

pub async fn update(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: UpdateRosterRequest = decode_body(body)?;
    let response = state
        .roster_service
        .update(&id, &req)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn delete(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    state.roster_service.delete(&id).await.map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

pub async fn add_character(
    state: Inject<AppState>,
    _user: AuthUser,
    Params(roster_id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: AddRosterCharacterRequest = decode_body(body)?;
    state
        .roster_service
        .add_character(&roster_id, &req)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "added": true })))
}

pub async fn remove_character(
    state: Inject<AppState>,
    _user: AuthUser,
    Params((roster_id, character_id)): Params<(Id, Id)>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    state
        .roster_service
        .remove_character(&roster_id, &character_id)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "removed": true })))
}
