use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use marvel_application::{TokenClaims, TokenService};
use marvel_core::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    role: String,
    exp: usize,
    iat: usize,
    typ: String,
}

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    algorithm: Algorithm,
    access_token_expiry: Duration,
    refresh_token_expiry: Duration,
}

impl JwtService {
    pub fn new(
        secret: &str,
        access_token_expiry: Duration,
        refresh_token_expiry: Duration,
    ) -> AppResult<Self> {
        if secret.len() < 32 {
            return Err(AppError::auth("JWT secret must be at least 32 bytes"));
        }

        let encoding_key = EncodingKey::from_secret(secret.as_bytes())
            .map_err(|e| AppError::auth(format!("failed to create encoding key: {}", e)))?;
        let decoding_key = DecodingKey::from_secret(secret.as_bytes())
            .map_err(|e| AppError::auth(format!("failed to create decoding key: {}", e)))?;

        Ok(Self {
            encoding_key,
            decoding_key,
            algorithm: Algorithm::HS256,
            access_token_expiry,
            refresh_token_expiry,
        })
    }

    pub fn with_defaults(secret: &str) -> AppResult<Self> {
        Self::new(
            secret,
            Duration::from_secs(marvel_core::constants::TOKEN_EXPIRY_SECONDS),
            Duration::from_secs(marvel_core::constants::REFRESH_TOKEN_EXPIRY_SECONDS),
        )
    }

    fn create_token(
        &self,
        user_id: &str,
        email: &str,
        role: &str,
        token_type: &str,
        expiry: Duration,
    ) -> AppResult<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::auth(format!("system time error: {}", e)))?
            .as_secs() as usize;

        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            exp: now + expiry.as_secs() as usize,
            iat: now,
            typ: token_type.to_string(),
        };

        let header = Header::new(self.algorithm);
        jsonwebtoken::encode(&header, &claims, &self.encoding_key)
            .map_err(|e| AppError::auth(format!("failed to encode token: {}", e)))
    }

    fn validate_token(&self, token: &str, expected_type: &str) -> AppResult<TokenClaims> {
        let mut validation = Validation::new(self.algorithm);
        validation.validate_exp = true;
        validation.validate_nbf = true;

        let token_data = jsonwebtoken::decode::<Claims>(token, &self.decoding_key, &validation)
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                    AppError::unauthorized("token has expired")
                }
                jsonwebtoken::errors::ErrorKind::InvalidToken => {
                    AppError::unauthorized("invalid token")
                }
                _ => AppError::unauthorized(format!("token validation failed: {}", e)),
            })?;

        if token_data.claims.typ != expected_type {
            return Err(AppError::unauthorized("invalid token type"));
        }

        Ok(TokenClaims {
            sub: token_data.claims.sub,
            email: token_data.claims.email,
            role: token_data.claims.role,
            token_type: token_data.claims.typ,
            exp: token_data.claims.exp,
            iat: token_data.claims.iat,
        })
    }
}

#[async_trait]
impl TokenService for JwtService {
    fn generate_access_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String> {
        self.create_token(user_id, email, role, "access", self.access_token_expiry)
    }

    fn generate_refresh_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String> {
        self.create_token(user_id, email, role, "refresh", self.refresh_token_expiry)
    }

    fn validate_access_token(&self, token: &str) -> AppResult<TokenClaims> {
        self.validate_token(token, "access")
    }

    fn validate_refresh_token(&self, token: &str) -> AppResult<TokenClaims> {
        self.validate_token(token, "refresh")
    }

    fn revoke_token(&self, _token: &str) -> AppResult<()> {
        Ok(())
    }
}
