use std::str::FromStr;
use std::sync::Arc;

use salvo::http::StatusCode;
use salvo::prelude::*;

use crate::handlers::error::render_error;
use crate::state::AppState;

use marvel_application::{CreateAppearanceRequest, UpdateAppearanceRequest};
use marvel_core::Id;

fn get_state(depot: &Depot, res: &mut Response) -> Option<Arc<AppState>> {
    depot
        .get_typed::<Arc<AppState>>()
        .ok()
        .cloned()
        .or_else(|| {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Text::Plain("State not available"));
            None
        })
}

#[handler]
pub async fn list_by_character(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let character_id_str: String = match req.param("character_id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing character_id parameter"));
            return;
        }
    };

    let character_id = match Id::from_str(&character_id_str) {
        Ok(id) => id,
        Err(_) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Invalid character_id parameter"));
            return;
        }
    };

    let page: u64 = req.query("page").unwrap_or(1);
    let limit: u64 = req.query("limit").unwrap_or(20);

    match state
        .appearance_service
        .list_by_character(&character_id, page, limit)
        .await
    {
        Ok(response) => {
            res.render(Json(response));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}

#[handler]
pub async fn get(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let id_str: String = match req.param("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing id parameter"));
            return;
        }
    };

    let id = match Id::from_str(&id_str) {
        Ok(id) => id,
        Err(_) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Invalid id parameter"));
            return;
        }
    };

    match state.appearance_service.get_by_id(&id).await {
        Ok(response) => {
            res.render(Json(response));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}

#[handler]
pub async fn create(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let character_id_str: String = match req.param("character_id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing character_id parameter"));
            return;
        }
    };

    let character_id = match Id::from_str(&character_id_str) {
        Ok(id) => id,
        Err(_) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Invalid character_id parameter"));
            return;
        }
    };

    let req_dto: CreateAppearanceRequest = match req.parse_json().await {
        Ok(v) => v,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain(format!("Invalid request: {}", e)));
            return;
        }
    };

    match state
        .appearance_service
        .create(&character_id, &req_dto)
        .await
    {
        Ok(response) => {
            res.status_code(StatusCode::CREATED);
            res.render(Json(response));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}

#[handler]
pub async fn update(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let id_str: String = match req.param("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing id parameter"));
            return;
        }
    };

    let id = match Id::from_str(&id_str) {
        Ok(id) => id,
        Err(_) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Invalid id parameter"));
            return;
        }
    };

    let req_dto: UpdateAppearanceRequest = match req.parse_json().await {
        Ok(v) => v,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain(format!("Invalid request: {}", e)));
            return;
        }
    };

    match state.appearance_service.update(&id, &req_dto).await {
        Ok(response) => {
            res.render(Json(response));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}

#[handler]
pub async fn delete(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let id_str: String = match req.param("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing id parameter"));
            return;
        }
    };

    let id = match Id::from_str(&id_str) {
        Ok(id) => id,
        Err(_) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Invalid id parameter"));
            return;
        }
    };

    match state.appearance_service.delete(&id).await {
        Ok(_) => {
            res.render(Json(serde_json::json!({ "deleted": true })));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}
