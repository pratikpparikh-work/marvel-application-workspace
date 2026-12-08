use std::sync::Arc;

use salvo::http::StatusCode;
use salvo::prelude::*;

use crate::extractors::AuthUser;
use crate::handlers::error::render_error;
use crate::state::AppState;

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
pub async fn sync_single(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let _user_id = match get_user_id(depot, res) {
        Some(id) => id,
        None => return,
    };

    let api_id: String = match req.param("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing id parameter"));
            return;
        }
    };

    match state.sync_service.sync_character_by_id(&api_id).await {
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
pub async fn search(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let _user_id = match get_user_id(depot, res) {
        Some(id) => id,
        None => return,
    };

    let query: String = match req.query("q") {
        Some(q) => q,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain("Missing 'q' query parameter"));
            return;
        }
    };

    match state.sync_service.search_and_sync(&query).await {
        Ok(results) => {
            res.render(Json(results));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}
