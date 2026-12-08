use serde::{Deserialize, Serialize};
use std::ops::Deref;

use marvel_core::constants::MAX_REAL_NAME_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RealName(String);

impl RealName {
    pub fn new(s: impl Into<String>) -> Result<Self, String> {
        let s = s.into();
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("real name must not be empty".to_string());
        }
        if trimmed.len() > MAX_REAL_NAME_LENGTH {
            return Err(format!(
                "real name must be at most {} characters",
                MAX_REAL_NAME_LENGTH
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for RealName {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::fmt::Display for RealName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for RealName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RealName {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

impl TryFrom<&str> for RealName {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_real_name_valid() {
        let name = RealName::new("Peter Parker").unwrap();
        assert_eq!(name.as_str(), "Peter Parker");
    }

    #[test]
    fn test_real_name_trims() {
        let name = RealName::new("  Peter Parker  ").unwrap();
        assert_eq!(name.as_str(), "Peter Parker");
    }

    #[test]
    fn test_real_name_empty() {
        assert!(RealName::new("").is_err());
        assert!(RealName::new("   ").is_err());
    }

    #[test]
    fn test_real_name_too_long() {
        let long = "a".repeat(MAX_REAL_NAME_LENGTH + 1);
        assert!(RealName::new(long).is_err());
    }

    #[test]
    fn test_real_name_max_length() {
        let max = "a".repeat(MAX_REAL_NAME_LENGTH);
        let name = RealName::new(max).unwrap();
        assert_eq!(name.as_str().len(), MAX_REAL_NAME_LENGTH);
    }

    #[test]
    fn test_real_name_display() {
        let name = RealName::new("Tony Stark").unwrap();
        assert_eq!(format!("{}", name), "Tony Stark");
    }

    #[test]
    fn test_real_name_serde() {
        let name = RealName::new("Bruce Banner").unwrap();
        let json = serde_json::to_string(&name).unwrap();
        let deserialized: RealName = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, name);
    }
}
