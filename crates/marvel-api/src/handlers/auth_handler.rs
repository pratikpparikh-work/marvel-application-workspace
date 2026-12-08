use salvo::http::StatusCode;
use salvo::prelude::*;

use crate::handlers::error::render_error;
use crate::state::AppState;

use marvel_application::{LoginRequest, RefreshRequest, RegisterRequest};

fn get_state(depot: &Depot, res: &mut Response) -> Option<std::sync::Arc<AppState>> {
    depot
        .get_typed::<std::sync::Arc<AppState>>()
        .ok()
        .cloned()
        .or_else(|| {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Text::Plain("State not available"));
            None
        })
}

#[handler]
pub async fn register(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let req_dto: RegisterRequest = match req.parse_json().await {
        Ok(v) => v,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain(format!("Invalid request: {}", e)));
            return;
        }
    };

    match state.auth_service.register(&req_dto).await {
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
pub async fn login(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let req_dto: LoginRequest = match req.parse_json().await {
        Ok(v) => v,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain(format!("Invalid request: {}", e)));
            return;
        }
    };

    match state.auth_service.login(&req_dto).await {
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
pub async fn refresh(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let req_dto: RefreshRequest = match req.parse_json().await {
        Ok(v) => v,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Text::Plain(format!("Invalid request: {}", e)));
            return;
        }
    };

    match state.auth_service.refresh(&req_dto).await {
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
pub async fn logout(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let state = match get_state(depot, res) {
        Some(s) => s,
        None => return,
    };

    let auth_header = match req.headers().get("Authorization") {
        Some(h) => h.to_str().unwrap_or(""),
        None => {
            res.status_code(StatusCode::UNAUTHORIZED);
            res.render(Text::Plain("Missing Authorization header"));
            return;
        }
    };

    let parts: Vec<&str> = auth_header.splitn(2, ' ').collect();
    if parts.len() != 2 || parts[0] != "Bearer" {
        res.status_code(StatusCode::UNAUTHORIZED);
        res.render(Text::Plain("Invalid Authorization header format"));
        return;
    }

    let token = parts[1];
    match state.auth_service.logout(token).await {
        Ok(_) => {
            res.render(Json(serde_json::json!({ "success": true })));
        }
        Err(e) => {
            let (status, body) = render_error(&e);
            res.status_code(status);
            res.render(body);
        }
    }
}
