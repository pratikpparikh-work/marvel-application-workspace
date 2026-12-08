use std::str::FromStr;
use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id};

use crate::dtos::{
    LoginRequest, LoginResponse, RefreshRequest, RefreshResponse, RegisterRequest,
    RegisterResponse, UserSummary,
};
use crate::traits::{PasswordHasher, TokenService, UserRepository};
use crate::validation::{validate_email, validate_password};

#[derive(Clone)]
pub struct AuthService {
    user_repo: Arc<dyn UserRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    token_service: Arc<dyn TokenService>,
}

impl AuthService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        token_service: Arc<dyn TokenService>,
    ) -> Self {
        Self {
            user_repo,
            password_hasher,
            token_service,
        }
    }

    pub async fn register(&self, req: &RegisterRequest) -> AppResult<RegisterResponse> {
        validate_email(&req.email)?;
        validate_password(&req.password)?;

        if self
            .user_repo
            .find_by_email(&req.email)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .is_some()
        {
            return Err(AppError::conflict("email already registered"));
        }

        let email =
            marvel_domain::value_objects::Email::new(&req.email).map_err(AppError::validation)?;
        let role = req.role.unwrap_or_default();
        let password_hash = self
            .password_hasher
            .hash(&req.password)
            .await
            .map_err(|e| AppError::auth(e.to_string()))?;

        let user = marvel_domain::User::new(email, password_hash, role);
        let saved = self
            .user_repo
            .save(&user)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(RegisterResponse {
            id: saved.id,
            email: saved.email.as_str().to_string(),
            role: saved.role,
            created_at: saved.timestamps.created_at,
        })
    }

    pub async fn login(&self, req: &LoginRequest) -> AppResult<LoginResponse> {
        validate_email(&req.email)?;

        let user = self
            .user_repo
            .find_by_email(&req.email)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::unauthorized("invalid email or password"))?;

        let valid = self
            .password_hasher
            .verify(&req.password, &user.password_hash)
            .await
            .map_err(|e| AppError::auth(e.to_string()))?;

        if !valid {
            return Err(AppError::unauthorized("invalid email or password"));
        }

        let user_id_str = user.id.to_string();
        let email_str = user.email.as_str().to_string();
        let role_str = user.role.to_string();

        let access_token = self
            .token_service
            .generate_access_token(&user_id_str, &email_str, &role_str)
            .map_err(|e| AppError::auth(e.to_string()))?;

        let refresh_token = self
            .token_service
            .generate_refresh_token(&user_id_str, &email_str, &role_str)
            .map_err(|e| AppError::auth(e.to_string()))?;

        Ok(LoginResponse {
            access_token,
            refresh_token,
            expires_in: marvel_core::constants::TOKEN_EXPIRY_SECONDS,
            user: UserSummary::from(user),
        })
    }

    pub async fn refresh(&self, req: &RefreshRequest) -> AppResult<RefreshResponse> {
        let claims = self
            .token_service
            .validate_refresh_token(&req.refresh_token)
            .map_err(|e| AppError::unauthorized(e.to_string()))?;

        let user = self
            .user_repo
            .find_by_id(&Id::from_str(&claims.sub).unwrap_or(Id::nil()))
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::unauthorized("user not found"))?;

        let user_id_str = user.id.to_string();
        let email_str = user.email.as_str().to_string();
        let role_str = user.role.to_string();

        let access_token = self
            .token_service
            .generate_access_token(&user_id_str, &email_str, &role_str)
            .map_err(|e| AppError::auth(e.to_string()))?;

        Ok(RefreshResponse {
            access_token,
            expires_in: marvel_core::constants::TOKEN_EXPIRY_SECONDS,
        })
    }

    pub async fn verify_token(&self, token: &str) -> AppResult<UserSummary> {
        let claims = self
            .token_service
            .validate_access_token(token)
            .map_err(|e| AppError::unauthorized(e.to_string()))?;

        let user_id = Id::from_str(&claims.sub).unwrap_or(Id::nil());
        let user = self
            .user_repo
            .find_by_id(&user_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::unauthorized("user not found"))?;

        Ok(UserSummary::from(user))
    }

    pub async fn logout(&self, token: &str) -> AppResult<()> {
        self.token_service
            .revoke_token(token)
            .map_err(|e| AppError::auth(e.to_string()))?;
        Ok(())
    }
}
