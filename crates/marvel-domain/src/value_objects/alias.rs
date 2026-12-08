use serde::{Deserialize, Serialize};
use std::ops::Deref;

use marvel_core::constants::MAX_ALIAS_LENGTH;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Alias(String);

impl Alias {
    pub fn new(s: impl Into<String>) -> Result<Self, String> {
        let s = s.into();
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("alias must not be empty".to_string());
        }
        if trimmed.len() > MAX_ALIAS_LENGTH {
            return Err(format!(
                "alias must be at most {} characters",
                MAX_ALIAS_LENGTH
            ));
        }
        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for Alias {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::fmt::Display for Alias {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Alias {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Alias {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

impl TryFrom<&str> for Alias {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alias_valid() {
        let alias = Alias::new("Spider-Man").unwrap();
        assert_eq!(alias.as_str(), "Spider-Man");
        assert_eq!(&*alias, "Spider-Man");
    }

    #[test]
    fn test_alias_trims_whitespace() {
        let alias = Alias::new("  Spider-Man  ").unwrap();
        assert_eq!(alias.as_str(), "Spider-Man");
    }

    #[test]
    fn test_alias_empty() {
        assert!(Alias::new("").is_err());
        assert!(Alias::new("   ").is_err());
    }

    #[test]
    fn test_alias_too_long() {
        let long = "a".repeat(MAX_ALIAS_LENGTH + 1);
        assert!(Alias::new(long).is_err());
    }

    #[test]
    fn test_alias_max_length() {
        let max = "a".repeat(MAX_ALIAS_LENGTH);
        let alias = Alias::new(max).unwrap();
        assert_eq!(alias.as_str().len(), MAX_ALIAS_LENGTH);
    }

    #[test]
    fn test_alias_display() {
        let alias = Alias::new("Iron Man").unwrap();
        assert_eq!(format!("{}", alias), "Iron Man");
    }

    #[test]
    fn test_alias_try_from_string() {
        let alias: Alias = "Thor".to_string().try_into().unwrap();
        assert_eq!(alias.as_str(), "Thor");
    }

    #[test]
    fn test_alias_try_from_str() {
        let alias: Alias = "Hulk".try_into().unwrap();
        assert_eq!(alias.as_str(), "Hulk");
    }

    #[test]
    fn test_alias_serde() {
        let alias = Alias::new("Black Panther").unwrap();
        let json = serde_json::to_string(&alias).unwrap();
        assert_eq!(json, "\"Black Panther\"");
        let deserialized: Alias = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, alias);
    }
}
