use std::str::FromStr;
use std::sync::Arc;

use salvo::http::StatusCode;
use salvo::prelude::*;

use crate::extractors::AuthUser;
use crate::handlers::error::render_error;
use crate::state::AppState;

use marvel_application::dtos::FavoriteResponse;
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

fn get_user_id(depot: &Depot, res: &mut Response) -> Option<Id> {
    match AuthUser::from_depot(depot) {
        Ok(user) => Some(user.id),
        Err((status, msg)) => {
            res.status_code(status);
            res.render(Text::Plain(msg));
            None
        }
    }
}

#[handler]
pub async fn list(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let user_id = match get_user_id(depot, res) {
        Some(id) => id,
        None => return,
    };

    let page: u64 = req.query("page").unwrap_or(1);
    let limit: u64 = req.query("limit").unwrap_or(20);

    match state
        .favorite_service
        .list_by_user(&user_id, page, limit)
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
pub async fn add(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let user_id = match get_user_id(depot, res) {
        Some(id) => id,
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

    match state.favorite_service.add(&user_id, &character_id).await {
        Ok(favorite) => {
            res.render(Json(FavoriteResponse::from(favorite)));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}

#[handler]
pub async fn remove(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let user_id = match get_user_id(depot, res) {
        Some(id) => id,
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

    match state.favorite_service.remove(&user_id, &character_id).await {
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
