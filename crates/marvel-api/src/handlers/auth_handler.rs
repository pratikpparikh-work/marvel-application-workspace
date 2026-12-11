use laravel::container::Inject;
use laravel::http::{Created, Json, Request};

use crate::handlers::error::{api_error, decode_body};
use crate::state::AppState;

use marvel_application::{LoginRequest, RefreshRequest, RegisterRequest};

pub async fn register(
    state: Inject<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Created<serde_json::Value>, laravel::Error> {
    let req: RegisterRequest = decode_body(body)?;
    let response = state.auth_service.register(&req).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Created(json))
}

pub async fn login(
    state: Inject<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: LoginRequest = decode_body(body)?;
    let response = state.auth_service.login(&req).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn refresh(
    state: Inject<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let req: RefreshRequest = decode_body(body)?;
    let response = state.auth_service.refresh(&req).await.map_err(api_error)?;
    let json = serde_json::to_value(response)?;
    Ok(Json(json))
}

pub async fn logout(
    state: Inject<AppState>,
    request: Request,
) -> Result<Json<serde_json::Value>, laravel::Error> {
    let Some(token) = request.bearer_token() else {
        return Err(laravel::abort(401));
    };
    let refresh_token = request
        .json::<serde_json::Value>()
        .ok()
        .and_then(|v| v.get("refresh_token")?.as_str().map(str::to_string));

    state
        .auth_service
        .logout(token, refresh_token.as_deref())
        .await
        .map_err(api_error)?;
    Ok(Json(serde_json::json!({ "success": true })))
}
