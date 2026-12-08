use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PowerCategory {
    #[default]
    Physical,
    Energy,
    Mental,
    Cosmic,
    Tech,
}

impl PowerCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Physical => "physical",
            Self::Energy => "energy",
            Self::Mental => "mental",
            Self::Cosmic => "cosmic",
            Self::Tech => "tech",
        }
    }
}

impl std::fmt::Display for PowerCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for PowerCategory {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "physical" => Ok(Self::Physical),
            "energy" => Ok(Self::Energy),
            "mental" => Ok(Self::Mental),
            "cosmic" => Ok(Self::Cosmic),
            "tech" => Ok(Self::Tech),
            _ => Err(format!("invalid power category: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_power_category_as_str() {
        assert_eq!(PowerCategory::Physical.as_str(), "physical");
        assert_eq!(PowerCategory::Energy.as_str(), "energy");
        assert_eq!(PowerCategory::Mental.as_str(), "mental");
        assert_eq!(PowerCategory::Cosmic.as_str(), "cosmic");
        assert_eq!(PowerCategory::Tech.as_str(), "tech");
    }

    #[test]
    fn test_power_category_display() {
        assert_eq!(PowerCategory::Physical.to_string(), "physical");
        assert_eq!(PowerCategory::Cosmic.to_string(), "cosmic");
    }

    #[test]
    fn test_power_category_from_str() {
        assert_eq!(
            "physical".parse::<PowerCategory>().unwrap(),
            PowerCategory::Physical
        );
        assert_eq!(
            "energy".parse::<PowerCategory>().unwrap(),
            PowerCategory::Energy
        );
        assert!("invalid".parse::<PowerCategory>().is_err());
    }

    #[test]
    fn test_power_category_default() {
        assert_eq!(PowerCategory::default(), PowerCategory::Physical);
    }

    #[test]
    fn test_power_category_serde() {
        let json = "\"physical\"";
        let pc: PowerCategory = serde_json::from_str(json).unwrap();
        assert_eq!(pc, PowerCategory::Physical);
        assert_eq!(serde_json::to_string(&pc).unwrap(), json);
    }
}
