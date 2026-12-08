use serde::{Deserialize, Serialize};
use std::ops::Deref;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Email(String);

impl Email {
    pub fn new(s: impl Into<String>) -> Result<Self, String> {
        let s = s.into();
        let trimmed = s.trim().to_lowercase();
        if trimmed.is_empty() {
            return Err("email must not be empty".to_string());
        }
        if !Self::is_valid(&trimmed) {
            return Err("invalid email format".to_string());
        }
        Ok(Self(trimmed))
    }

    fn is_valid(email: &str) -> bool {
        if email.len() > 254 {
            return false;
        }
        let parts: Vec<&str> = email.split('@').collect();
        if parts.len() != 2 {
            return false;
        }
        let (local, domain) = (parts[0], parts[1]);
        if local.is_empty() || domain.is_empty() {
            return false;
        }
        if local.len() > 64 {
            return false;
        }
        if !domain.contains('.') {
            return false;
        }
        if local.starts_with('.') || local.ends_with('.') {
            return false;
        }
        if local.contains("..") {
            return false;
        }
        true
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for Email {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::fmt::Display for Email {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Email {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Email {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

impl TryFrom<&str> for Email {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_valid() {
        let email = Email::new("user@example.com").unwrap();
        assert_eq!(email.as_str(), "user@example.com");
    }

    #[test]
    fn test_email_lowercase() {
        let email = Email::new("User@Example.COM").unwrap();
        assert_eq!(email.as_str(), "user@example.com");
    }

    #[test]
    fn test_email_trims() {
        let email = Email::new("  user@example.com  ").unwrap();
        assert_eq!(email.as_str(), "user@example.com");
    }

    #[test]
    fn test_email_empty() {
        assert!(Email::new("").is_err());
        assert!(Email::new("   ").is_err());
    }

    #[test]
    fn test_email_no_at() {
        assert!(Email::new("userexample.com").is_err());
    }

    #[test]
    fn test_email_no_domain() {
        assert!(Email::new("user@").is_err());
    }

    #[test]
    fn test_email_no_local() {
        assert!(Email::new("@example.com").is_err());
    }

    #[test]
    fn test_email_no_dot_in_domain() {
        assert!(Email::new("user@examplecom").is_err());
    }

    #[test]
    fn test_email_double_dot() {
        assert!(Email::new("user..name@example.com").is_err());
    }

    #[test]
    fn test_email_leading_dot() {
        assert!(Email::new(".user@example.com").is_err());
    }

    #[test]
    fn test_email_display() {
        let email = Email::new("test@example.com").unwrap();
        assert_eq!(format!("{}", email), "test@example.com");
    }

    #[test]
    fn test_email_serde() {
        let email = Email::new("test@example.com").unwrap();
        let json = serde_json::to_string(&email).unwrap();
        let deserialized: Email = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, email);
    }
}
