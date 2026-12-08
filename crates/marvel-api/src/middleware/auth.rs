use salvo::http::StatusCode;
use salvo::prelude::*;

use marvel_application::AuthService;

#[derive(Clone)]
pub struct AuthMiddleware {
    auth_service: AuthService,
}

impl AuthMiddleware {
    pub fn new(auth_service: AuthService) -> Self {
        Self { auth_service }
    }
}

#[handler]
impl AuthMiddleware {
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        let auth_header = match req.headers().get("Authorization") {
            Some(h) => h.to_str().unwrap_or(""),
            None => {
                res.status_code(StatusCode::UNAUTHORIZED);
                res.render(Text::Plain("Missing Authorization header"));
                ctrl.skip_rest();
                return;
            }
        };

        let parts: Vec<&str> = auth_header.splitn(2, ' ').collect();
        if parts.len() != 2 || parts[0] != "Bearer" {
            res.status_code(StatusCode::UNAUTHORIZED);
            res.render(Text::Plain("Invalid Authorization header format"));
            ctrl.skip_rest();
            return;
        }

        let token = parts[1];
        match self.auth_service.verify_token(token).await {
            Ok(user) => {
                depot.insert("user_id", user.id.to_string());
                depot.insert("user_email", user.email.clone());
                depot.insert("user_role", user.role.to_string());
                ctrl.call_next(req, depot, res).await;
            }
            Err(_) => {
                res.status_code(StatusCode::UNAUTHORIZED);
                res.render(Text::Plain("Invalid or expired token"));
                ctrl.skip_rest();
            }
        }
    }
}
