use std::str::FromStr;

use laravel::container::Inject;
use laravel::http::{Json, Query};
use laravel::routing::Params;

use crate::extractors::CharacterListQuery;
use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{CharacterFilter, UpdateCharacterRequest};
use marvel_core::Id;

pub async fn list(
    state: Inject<AppState>,
    Query(params): Query<CharacterListQuery>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let page = params.page();
    let limit = params.limit();

    let filter = CharacterFilter {
        team_id: params.team_id.as_ref().and_then(|s| Id::from_str(s).ok()),
        power_id: params.power_id.as_ref().and_then(|s| Id::from_str(s).ok()),
        alignment: params.alignment.as_ref().and_then(|s| s.parse().ok()),
        media_type: params.media_type.as_ref().and_then(|s| s.parse().ok()),
        search: params.search.clone(),
    };

    let response = state
        .character_service
        .list(page, limit, &filter)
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
        .character_service
        .get_by_id(&id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn update(
    state: Inject<AppState>,
    Params(id): Params<Id>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: UpdateCharacterRequest = decode_body(body)?;
    let response = state
        .character_service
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
        .character_service
        .delete(&id)
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

pub async fn get_powers(
    state: Inject<AppState>,
    Params(id): Params<Id>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let response = state
        .character_service
        .get_by_id(&id)
        .await
        .map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}
