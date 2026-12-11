use laravel::axum::extract::FromRequestParts;

use marvel_core::Id;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Id,
    pub email: String,
    pub role: String,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    pub fn is_moderator_or_above(&self) -> bool {
        self.role == "admin" || self.role == "moderator"
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = laravel::Error;

    async fn from_request_parts(
        parts: &mut laravel::axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or_else(|| laravel::abort(401))
    }
}
