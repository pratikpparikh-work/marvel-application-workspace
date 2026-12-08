use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    #[default]
    Comic,
    Film,
    Tv,
    Game,
}

impl MediaType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Comic => "comic",
            Self::Film => "film",
            Self::Tv => "tv",
            Self::Game => "game",
        }
    }
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for MediaType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "comic" => Ok(Self::Comic),
            "film" => Ok(Self::Film),
            "tv" => Ok(Self::Tv),
            "game" => Ok(Self::Game),
            _ => Err(format!("invalid media type: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_type_as_str() {
        assert_eq!(MediaType::Comic.as_str(), "comic");
        assert_eq!(MediaType::Film.as_str(), "film");
        assert_eq!(MediaType::Tv.as_str(), "tv");
        assert_eq!(MediaType::Game.as_str(), "game");
    }

    #[test]
    fn test_media_type_display() {
        assert_eq!(MediaType::Comic.to_string(), "comic");
        assert_eq!(MediaType::Film.to_string(), "film");
    }

    #[test]
    fn test_media_type_from_str() {
        assert_eq!("comic".parse::<MediaType>().unwrap(), MediaType::Comic);
        assert_eq!("film".parse::<MediaType>().unwrap(), MediaType::Film);
        assert_eq!("tv".parse::<MediaType>().unwrap(), MediaType::Tv);
        assert_eq!("game".parse::<MediaType>().unwrap(), MediaType::Game);
        assert!("invalid".parse::<MediaType>().is_err());
    }

    #[test]
    fn test_media_type_default() {
        assert_eq!(MediaType::default(), MediaType::Comic);
    }

    #[test]
    fn test_media_type_serde() {
        let json = "\"comic\"";
        let mt: MediaType = serde_json::from_str(json).unwrap();
        assert_eq!(mt, MediaType::Comic);
        assert_eq!(serde_json::to_string(&mt).unwrap(), json);
    }
}
