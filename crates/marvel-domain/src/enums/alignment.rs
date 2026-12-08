use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Alignment {
    #[default]
    Hero,
    Villain,
    AntiHero,
}

impl Alignment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hero => "hero",
            Self::Villain => "villain",
            Self::AntiHero => "anti_hero",
        }
    }
}

impl std::fmt::Display for Alignment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for Alignment {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "hero" => Ok(Self::Hero),
            "villain" => Ok(Self::Villain),
            "anti_hero" | "antihero" | "anti-hero" => Ok(Self::AntiHero),
            _ => Err(format!("invalid alignment: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment_as_str() {
        assert_eq!(Alignment::Hero.as_str(), "hero");
        assert_eq!(Alignment::Villain.as_str(), "villain");
        assert_eq!(Alignment::AntiHero.as_str(), "anti_hero");
    }

    #[test]
    fn test_alignment_display() {
        assert_eq!(Alignment::Hero.to_string(), "hero");
        assert_eq!(Alignment::Villain.to_string(), "villain");
        assert_eq!(Alignment::AntiHero.to_string(), "anti_hero");
    }

    #[test]
    fn test_alignment_from_str() {
        assert_eq!("hero".parse::<Alignment>().unwrap(), Alignment::Hero);
        assert_eq!("villain".parse::<Alignment>().unwrap(), Alignment::Villain);
        assert_eq!(
            "anti_hero".parse::<Alignment>().unwrap(),
            Alignment::AntiHero
        );
        assert_eq!(
            "antihero".parse::<Alignment>().unwrap(),
            Alignment::AntiHero
        );
        assert!("invalid".parse::<Alignment>().is_err());
    }

    #[test]
    fn test_alignment_default() {
        assert_eq!(Alignment::default(), Alignment::Hero);
    }

    #[test]
    fn test_alignment_serde() {
        let json = "\"hero\"";
        let alignment: Alignment = serde_json::from_str(json).unwrap();
        assert_eq!(alignment, Alignment::Hero);
        assert_eq!(serde_json::to_string(&alignment).unwrap(), json);
    }
}
