use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    NotFound,
    ValidationError,
    Unauthorized,
    Forbidden,
    Conflict,
    RateLimited,
    Internal,
}

impl fmt::Display for ErrorCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "NOT_FOUND"),
            Self::ValidationError => write!(f, "VALIDATION_ERROR"),
            Self::Unauthorized => write!(f, "UNAUTHORIZED"),
            Self::Forbidden => write!(f, "FORBIDDEN"),
            Self::Conflict => write!(f, "CONFLICT"),
            Self::RateLimited => write!(f, "RATE_LIMITED"),
            Self::Internal => write!(f, "INTERNAL_ERROR"),
        }
    }
}

impl ErrorCategory {
    pub fn status_code(&self) -> u16 {
        match self {
            Self::NotFound => 404,
            Self::ValidationError => 400,
            Self::Unauthorized => 401,
            Self::Forbidden => 403,
            Self::Conflict => 409,
            Self::RateLimited => 429,
            Self::Internal => 500,
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{category}: {message}")]
    Category {
        category: ErrorCategory,
        message: String,
        details: Vec<ErrorDetail>,
    },

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Validation failed: {message}")]
    ValidationDetailed {
        message: String,
        details: Vec<ErrorDetail>,
    },

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Rate limited: {0}")]
    RateLimited(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("External service error: {0}")]
    External(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub field: String,
    pub message: String,
}

impl AppError {
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::Category { category, .. } => *category,
            Self::NotFound(_) => ErrorCategory::NotFound,
            Self::Validation(_) => ErrorCategory::ValidationError,
            Self::ValidationDetailed { .. } => ErrorCategory::ValidationError,
            Self::Unauthorized(_) => ErrorCategory::Unauthorized,
            Self::Forbidden(_) => ErrorCategory::Forbidden,
            Self::Conflict(_) => ErrorCategory::Conflict,
            Self::RateLimited(_) => ErrorCategory::RateLimited,
            Self::Internal(_)
            | Self::Database(_)
            | Self::Cache(_)
            | Self::Auth(_)
            | Self::Serialization(_)
            | Self::External(_) => ErrorCategory::Internal,
        }
    }

    pub fn status_code(&self) -> u16 {
        self.category().status_code()
    }

    pub fn details(&self) -> Vec<ErrorDetail> {
        match self {
            Self::Category { details, .. } => details.clone(),
            Self::ValidationDetailed { details, .. } => details.clone(),
            _ => vec![],
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn validation_detailed(msg: impl Into<String>, details: Vec<ErrorDetail>) -> Self {
        Self::ValidationDetailed {
            message: msg.into(),
            details,
        }
    }

    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }

    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }

    pub fn rate_limited(msg: impl Into<String>) -> Self {
        Self::RateLimited(msg.into())
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    pub fn database(msg: impl Into<String>) -> Self {
        Self::Database(msg.into())
    }

    pub fn cache(msg: impl Into<String>) -> Self {
        Self::Cache(msg.into())
    }

    pub fn auth(msg: impl Into<String>) -> Self {
        Self::Auth(msg.into())
    }

    pub fn serialization(msg: impl Into<String>) -> Self {
        Self::Serialization(msg.into())
    }

    pub fn external(msg: impl Into<String>) -> Self {
        Self::External(msg.into())
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_category_status_codes() {
        assert_eq!(ErrorCategory::NotFound.status_code(), 404);
        assert_eq!(ErrorCategory::ValidationError.status_code(), 400);
        assert_eq!(ErrorCategory::Unauthorized.status_code(), 401);
        assert_eq!(ErrorCategory::Forbidden.status_code(), 403);
        assert_eq!(ErrorCategory::Conflict.status_code(), 409);
        assert_eq!(ErrorCategory::RateLimited.status_code(), 429);
        assert_eq!(ErrorCategory::Internal.status_code(), 500);
    }

    #[test]
    fn test_error_category_display() {
        assert_eq!(ErrorCategory::NotFound.to_string(), "NOT_FOUND");
        assert_eq!(
            ErrorCategory::ValidationError.to_string(),
            "VALIDATION_ERROR"
        );
        assert_eq!(ErrorCategory::Unauthorized.to_string(), "UNAUTHORIZED");
        assert_eq!(ErrorCategory::Forbidden.to_string(), "FORBIDDEN");
        assert_eq!(ErrorCategory::Conflict.to_string(), "CONFLICT");
        assert_eq!(ErrorCategory::RateLimited.to_string(), "RATE_LIMITED");
        assert_eq!(ErrorCategory::Internal.to_string(), "INTERNAL_ERROR");
    }

    #[test]
    fn test_app_error_not_found() {
        let err = AppError::not_found("character not found");
        assert_eq!(err.category(), ErrorCategory::NotFound);
        assert_eq!(err.status_code(), 404);
        assert!(err.to_string().contains("character not found"));
    }

    #[test]
    fn test_app_error_validation_detailed() {
        let details = vec![ErrorDetail {
            field: "alias".to_string(),
            message: "must not be empty".to_string(),
        }];
        let err = AppError::validation_detailed("validation failed", details.clone());
        assert_eq!(err.category(), ErrorCategory::ValidationError);
        assert_eq!(err.details(), details);
    }

    #[test]
    fn test_app_error_unauthorized() {
        let err = AppError::unauthorized("invalid token");
        assert_eq!(err.category(), ErrorCategory::Unauthorized);
        assert_eq!(err.status_code(), 401);
    }

    #[test]
    fn test_app_error_conflict() {
        let err = AppError::conflict("email already exists");
        assert_eq!(err.category(), ErrorCategory::Conflict);
        assert_eq!(err.status_code(), 409);
    }

    #[test]
    fn test_app_error_internal() {
        let err = AppError::internal("something went wrong");
        assert_eq!(err.category(), ErrorCategory::Internal);
        assert_eq!(err.status_code(), 500);
    }

    #[test]
    #[allow(clippy::unnecessary_literal_unwrap)]
    fn test_app_result() {
        let ok: AppResult<i32> = Ok(42);
        assert_eq!(ok.unwrap(), 42);

        let err: AppResult<i32> = Err(AppError::not_found("not found"));
        assert!(err.is_err());
    }
}
