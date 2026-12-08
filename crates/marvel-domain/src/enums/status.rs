use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Active,
    Retired,
    Deceased,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Retired => "retired",
            Self::Deceased => "deceased",
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for Status {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "retired" => Ok(Self::Retired),
            "deceased" => Ok(Self::Deceased),
            _ => Err(format!("invalid status: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_as_str() {
        assert_eq!(Status::Active.as_str(), "active");
        assert_eq!(Status::Retired.as_str(), "retired");
        assert_eq!(Status::Deceased.as_str(), "deceased");
    }

    #[test]
    fn test_status_display() {
        assert_eq!(Status::Active.to_string(), "active");
        assert_eq!(Status::Retired.to_string(), "retired");
    }

    #[test]
    fn test_status_from_str() {
        assert_eq!("active".parse::<Status>().unwrap(), Status::Active);
        assert_eq!("retired".parse::<Status>().unwrap(), Status::Retired);
        assert_eq!("deceased".parse::<Status>().unwrap(), Status::Deceased);
        assert!("invalid".parse::<Status>().is_err());
    }

    #[test]
    fn test_status_default() {
        assert_eq!(Status::default(), Status::Active);
    }

    #[test]
    fn test_status_serde() {
        let json = "\"active\"";
        let status: Status = serde_json::from_str(json).unwrap();
        assert_eq!(status, Status::Active);
        assert_eq!(serde_json::to_string(&status).unwrap(), json);
    }
}
