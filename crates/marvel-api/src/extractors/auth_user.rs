use std::str::FromStr;

use salvo::http::StatusCode;
use salvo::prelude::*;

use marvel_core::Id;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Id,
    pub email: String,
    pub role: String,
}

impl AuthUser {
    pub fn from_depot(depot: &Depot) -> Result<Self, (StatusCode, String)> {
        let user_id = depot
            .get::<String>("user_id")
            .map_err(|_| (StatusCode::UNAUTHORIZED, "not authenticated".to_string()))?;
        let email = depot
            .get::<String>("user_email")
            .map_err(|_| (StatusCode::UNAUTHORIZED, "not authenticated".to_string()))?;
        let role = depot
            .get::<String>("user_role")
            .map_err(|_| (StatusCode::UNAUTHORIZED, "not authenticated".to_string()))?;

        let id = Id::from_str(user_id)
            .map_err(|e| (StatusCode::UNAUTHORIZED, format!("invalid user id: {}", e)))?;

        Ok(AuthUser {
            id,
            email: email.clone(),
            role: role.clone(),
        })
    }

    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_moderator_or_above(&self) -> bool {
        self.role == "admin" || self.role == "moderator"
    }
}
