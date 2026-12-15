pub mod releases;

use marvel_core::AppResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerStats {
    pub intelligence: Option<String>,
    pub strength: Option<String>,
    pub speed: Option<String>,
    pub durability: Option<String>,
    pub power: Option<String>,
    pub combat: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Biography {
    #[serde(rename = "full-name")]
    pub full_name: String,
    pub aliases: Vec<String>,
    #[serde(rename = "place-of-birth")]
    pub place_of_birth: String,
    #[serde(rename = "first-appearance")]
    pub first_appearance: String,
    pub publisher: String,
    pub alignment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Appearance {
    pub gender: String,
    pub race: String,
    #[serde(default)]
    pub height: Vec<String>,
    #[serde(default)]
    pub weight: Vec<String>,
    #[serde(rename = "eye-color")]
    pub eye_color: String,
    #[serde(rename = "hair-color")]
    pub hair_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Work {
    pub occupation: String,
    pub base: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connections {
    #[serde(rename = "group-affiliation")]
    pub group_affiliation: String,
    pub relatives: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuperheroCharacter {
    pub id: String,
    pub name: String,
    pub powerstats: PowerStats,
    pub biography: Biography,
    pub appearance: Appearance,
    pub work: Work,
    pub connections: Connections,
    pub image: Image,
}

#[async_trait::async_trait]
pub trait ExternalApiClient: Send + Sync {
    async fn fetch_character(&self, id: &str) -> AppResult<SuperheroCharacter>;
    async fn search_characters(&self, query: &str) -> AppResult<Vec<SuperheroCharacter>>;
}

pub fn parse_alignment(s: &str) -> marvel_domain::Alignment {
    match s.to_lowercase().as_str() {
        "good" => marvel_domain::Alignment::Hero,
        "bad" => marvel_domain::Alignment::Villain,
        "neutral" => marvel_domain::Alignment::AntiHero,
        _ => marvel_domain::Alignment::Hero,
    }
}

pub fn parse_first_appearance_year(s: &str) -> Option<chrono::NaiveDate> {
    let s = s.trim();
    if s.is_empty() || s == "-" {
        return None;
    }
    let parts: Vec<&str> = s.split_whitespace().collect();
    for part in parts {
        if part.len() == 4 && part.chars().all(|c| c.is_ascii_digit()) {
            let year: i32 = part.parse().ok()?;
            return chrono::NaiveDate::from_ymd_opt(year, 1, 1);
        }
    }
    if let Some(paren) = s.find('(') {
        let inside = &s[paren + 1..];
        if let Some(close) = inside.find(')') {
            let content = &inside[..close];
            let parts: Vec<&str> = content.split_whitespace().collect();
            for part in parts {
                if part.len() == 4 && part.chars().all(|c| c.is_ascii_digit()) {
                    let year: i32 = part.parse().ok()?;
                    return chrono::NaiveDate::from_ymd_opt(year, 1, 1);
                }
            }
        }
    }
    None
}
