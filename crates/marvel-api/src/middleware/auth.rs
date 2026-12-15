use laravel::container::Inject;
use laravel::http::{Next, Request, Response};

use crate::extractors::AuthUser;
use crate::state::AppState;

#[laravel::http::middleware]
pub async fn auth_middleware(
    state: Inject<AppState>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let token = request
        .bearer_token()
        .ok_or_else(|| laravel::abort(401))?
        .to_string();

    let user = state.auth_service.verify_token(&token).await.map_err(|e| {
        tracing::warn!(error = %e, "rejected bearer token");
        laravel::abort(401)
    })?;

    request.extensions_mut().insert(AuthUser {
        id: user.id,
        email: user.email,
        role: user.role.to_string(),
    });

    Ok(next.run(request).await)
}
