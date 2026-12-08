use async_trait::async_trait;

use marvel_core::AppResult;

#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &str) -> AppResult<String>;
    async fn verify(&self, password: &str, hash: &str) -> AppResult<bool>;
}

#[derive(Debug, Clone)]
pub struct TokenClaims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub token_type: String,
    pub exp: usize,
    pub iat: usize,
}

#[async_trait]
pub trait TokenService: Send + Sync {
    fn generate_access_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String>;
    fn generate_refresh_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String>;
    fn validate_access_token(&self, token: &str) -> AppResult<TokenClaims>;
    fn validate_refresh_token(&self, token: &str) -> AppResult<TokenClaims>;
    fn revoke_token(&self, token: &str) -> AppResult<()>;
}
