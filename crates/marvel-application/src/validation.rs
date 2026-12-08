use std::time::Duration;

use marvel_core::{
    constants::{
        MAX_ALIAS_LENGTH, MAX_PASSWORD_LENGTH, MAX_POWER_NAME_LENGTH, MAX_REAL_NAME_LENGTH,
        MAX_ROSTER_NAME_LENGTH, MAX_TEAM_NAME_LENGTH, MIN_PASSWORD_LENGTH,
    },
    AppError, AppResult, ErrorDetail,
};

pub fn validate_string_field(
    value: &str,
    field_name: &str,
    min_len: usize,
    max_len: usize,
) -> AppResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: field_name.to_string(),
                message: "must not be empty".to_string(),
            }],
        ));
    }
    if trimmed.len() < min_len {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: field_name.to_string(),
                message: format!("must be at least {} characters", min_len),
            }],
        ));
    }
    if trimmed.len() > max_len {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: field_name.to_string(),
                message: format!("must be at most {} characters", max_len),
            }],
        ));
    }
    Ok(())
}

pub fn validate_password(password: &str) -> AppResult<()> {
    if password.len() < MIN_PASSWORD_LENGTH {
        return Err(AppError::validation_detailed(
            "password too weak",
            vec![ErrorDetail {
                field: "password".to_string(),
                message: format!("must be at least {} characters", MIN_PASSWORD_LENGTH),
            }],
        ));
    }
    if password.len() > MAX_PASSWORD_LENGTH {
        return Err(AppError::validation_detailed(
            "password too long",
            vec![ErrorDetail {
                field: "password".to_string(),
                message: format!("must be at most {} characters", MAX_PASSWORD_LENGTH),
            }],
        ));
    }
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());

    let mut details = Vec::new();
    if !has_upper {
        details.push(ErrorDetail {
            field: "password".to_string(),
            message: "must contain at least one uppercase letter".to_string(),
        });
    }
    if !has_lower {
        details.push(ErrorDetail {
            field: "password".to_string(),
            message: "must contain at least one lowercase letter".to_string(),
        });
    }
    if !has_digit {
        details.push(ErrorDetail {
            field: "password".to_string(),
            message: "must contain at least one digit".to_string(),
        });
    }

    if !details.is_empty() {
        return Err(AppError::validation_detailed("password too weak", details));
    }

    Ok(())
}

pub fn validate_alias(alias: &str) -> AppResult<()> {
    validate_string_field(alias, "alias", 1, MAX_ALIAS_LENGTH)
}

pub fn validate_real_name(name: &str) -> AppResult<()> {
    validate_string_field(name, "real_name", 1, MAX_REAL_NAME_LENGTH)
}

pub fn validate_team_name(name: &str) -> AppResult<()> {
    validate_string_field(name, "name", 1, MAX_TEAM_NAME_LENGTH)
}

pub fn validate_power_name(name: &str) -> AppResult<()> {
    validate_string_field(name, "name", 1, MAX_POWER_NAME_LENGTH)
}

pub fn validate_roster_name(name: &str) -> AppResult<()> {
    validate_string_field(name, "name", 1, MAX_ROSTER_NAME_LENGTH)
}

pub fn validate_email(email: &str) -> AppResult<()> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: "email".to_string(),
                message: "must not be empty".to_string(),
            }],
        ));
    }
    let parts: Vec<&str> = trimmed.split('@').collect();
    if parts.len() != 2 {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: "email".to_string(),
                message: "invalid email format".to_string(),
            }],
        ));
    }
    if parts[0].is_empty() || parts[1].is_empty() || !parts[1].contains('.') {
        return Err(AppError::validation_detailed(
            "validation failed",
            vec![ErrorDetail {
                field: "email".to_string(),
                message: "invalid email format".to_string(),
            }],
        ));
    }
    Ok(())
}

pub fn validate_pagination(page: u64, limit: u64) -> AppResult<(u64, u64)> {
    let clamped_page = if page == 0 { 1 } else { page };
    let clamped_limit = if limit == 0 {
        marvel_core::constants::DEFAULT_PAGE_SIZE
    } else if limit > marvel_core::constants::MAX_PAGE_SIZE {
        marvel_core::constants::MAX_PAGE_SIZE
    } else {
        limit
    };
    Ok((clamped_page, clamped_limit))
}

pub fn validate_ttl(ttl: Duration) -> AppResult<Duration> {
    if ttl.is_zero() {
        return Err(AppError::validation("ttl must be greater than zero"));
    }
    Ok(ttl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use marvel_core::constants::{DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE};

    #[test]
    fn test_validate_string_field_valid() {
        assert!(validate_string_field("hello", "field", 1, 100).is_ok());
    }

    #[test]
    fn test_validate_string_field_empty() {
        let result = validate_string_field("", "field", 1, 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_string_field_too_short() {
        let result = validate_string_field("a", "field", 3, 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_string_field_too_long() {
        let result = validate_string_field(&"a".repeat(101), "field", 1, 100);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_string_field_trims() {
        assert!(validate_string_field("  hello  ", "field", 1, 100).is_ok());
    }

    #[test]
    fn test_validate_password_valid() {
        assert!(validate_password("Password1").is_ok());
        assert!(validate_password("Abcdefg1!").is_ok());
    }

    #[test]
    fn test_validate_password_too_short() {
        assert!(validate_password("Pass1").is_err());
    }

    #[test]
    fn test_validate_password_no_upper() {
        assert!(validate_password("password1").is_err());
    }

    #[test]
    fn test_validate_password_no_lower() {
        assert!(validate_password("PASSWORD1").is_err());
    }

    #[test]
    fn test_validate_password_no_digit() {
        assert!(validate_password("Password").is_err());
    }

    #[test]
    fn test_validate_email_valid() {
        assert!(validate_email("user@example.com").is_ok());
        assert!(validate_email("test.user+tag@sub.example.org").is_ok());
    }

    #[test]
    fn test_validate_email_empty() {
        assert!(validate_email("").is_err());
    }

    #[test]
    fn test_validate_email_no_at() {
        assert!(validate_email("userexample.com").is_err());
    }

    #[test]
    fn test_validate_email_no_domain() {
        assert!(validate_email("user@").is_err());
    }

    #[test]
    fn test_validate_email_no_local() {
        assert!(validate_email("@example.com").is_err());
    }

    #[test]
    fn test_validate_email_no_dot() {
        assert!(validate_email("user@examplecom").is_err());
    }

    #[test]
    fn test_validate_pagination() {
        let (page, limit) = validate_pagination(1, 20).unwrap();
        assert_eq!(page, 1);
        assert_eq!(limit, 20);
    }

    #[test]
    fn test_validate_pagination_clamps_zero_page() {
        let (page, _) = validate_pagination(0, 20).unwrap();
        assert_eq!(page, 1);
    }

    #[test]
    fn test_validate_pagination_clamps_zero_limit() {
        let (_, limit) = validate_pagination(1, 0).unwrap();
        assert_eq!(limit, DEFAULT_PAGE_SIZE);
    }

    #[test]
    fn test_validate_pagination_clamps_over_max() {
        let (_, limit) = validate_pagination(1, 200).unwrap();
        assert_eq!(limit, MAX_PAGE_SIZE);
    }

    #[test]
    fn test_validate_alias() {
        assert!(validate_alias("Spider-Man").is_ok());
        assert!(validate_alias("").is_err());
        assert!(validate_alias(&"a".repeat(101)).is_err());
    }

    #[test]
    fn test_validate_team_name() {
        assert!(validate_team_name("Avengers").is_ok());
        assert!(validate_team_name("").is_err());
    }

    #[test]
    fn test_validate_power_name() {
        assert!(validate_power_name("Super Strength").is_ok());
        assert!(validate_power_name("").is_err());
    }

    #[test]
    fn test_validate_roster_name() {
        assert!(validate_roster_name("My Team").is_ok());
        assert!(validate_roster_name("").is_err());
    }

    #[test]
    fn test_validate_ttl() {
        assert!(validate_ttl(Duration::from_secs(60)).is_ok());
    }

    #[test]
    fn test_validate_ttl_zero() {
        assert!(validate_ttl(Duration::ZERO).is_err());
    }
}
