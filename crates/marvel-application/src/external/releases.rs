use async_trait::async_trait;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use marvel_core::{AppError, AppResult};
use marvel_domain::{Character, ComicDetails, Release, ReleaseStatus};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum MetadataError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("OMDb key rejected, check MARVEL_EXTERNAL__OMDB_API_KEY")]
    InvalidKey,
    #[error("OMDb request limit reached")]
    RateLimited,
    #[error("temporary failure: {0}")]
    Transient(String),
    #[error("invalid response: {0}")]
    Invalid(String),
}

impl MetadataError {
    pub fn stops_run(&self) -> bool {
        matches!(self, Self::InvalidKey | Self::RateLimited)
    }
}

impl From<MetadataError> for AppError {
    fn from(e: MetadataError) -> Self {
        match e {
            MetadataError::NotFound(m) => AppError::not_found(m),
            MetadataError::RateLimited => AppError::rate_limited("OMDb request limit reached"),
            other => AppError::external(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MovieMetadata {
    pub imdb_id: String,
    pub title: String,
    pub released: Option<NaiveDate>,
    pub runtime_minutes: Option<i32>,
    pub rated: Option<String>,
    pub director: Option<String>,
    pub genres: Vec<String>,
    pub plot: Option<String>,
    pub poster_url: Option<String>,
    pub imdb_rating: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MovieCandidate {
    pub imdb_id: String,
    pub title: String,
    pub year: String,
    pub poster_url: Option<String>,
    pub in_catalog: bool,
}

#[async_trait]
pub trait MovieMetadataClient: Send + Sync {
    async fn fetch_by_imdb_id(&self, imdb_id: &str) -> Result<MovieMetadata, MetadataError>;
    async fn search(
        &self,
        query: &str,
        year: Option<i32>,
    ) -> Result<Vec<MovieCandidate>, MetadataError>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CuratedMovie {
    pub imdb_id: String,
    pub title: String,
    pub release_date: NaiveDate,
    pub release_date_override: Option<NaiveDate>,
    pub status: ReleaseStatus,
    pub characters: Vec<String>,
}

pub fn character_matches(refs: &[String], character: &Character) -> bool {
    match character
        .external_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(external_id) => refs.iter().any(|r| r.trim() == external_id),
        None => {
            let alias = character.alias.as_str();
            refs.iter().any(|r| r.trim().eq_ignore_ascii_case(alias))
        }
    }
}

impl CuratedMovie {
    pub fn matches(&self, character: &Character) -> bool {
        character_matches(&self.characters, character)
    }

    pub fn to_release(&self) -> Release {
        let date = self.release_date_override.unwrap_or(self.release_date);
        let mut release =
            Release::new_movie(self.title.clone(), date, self.imdb_id.clone(), "seed");
        release.release_date_override = self.release_date_override;
        release.status = self.status;
        release
    }
}

pub trait MovieCatalog: Send + Sync {
    fn load(&self) -> AppResult<Vec<CuratedMovie>>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComicReleaseRecord {
    pub external_id: String,
    pub title: String,
    pub on_sale_date: NaiveDate,
    pub details: ComicDetails,
    pub cover_url: Option<String>,
    pub description: Option<String>,
    pub characters: Vec<String>,
}

impl ComicReleaseRecord {
    pub fn to_release(&self, source: &str) -> Release {
        let mut release = Release::new_comic(
            self.title.clone(),
            self.on_sale_date,
            source,
            self.external_id.clone(),
            self.details.clone(),
        );
        release.image_url = self.cover_url.clone();
        release.description = self.description.clone();
        release
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComicBatch {
    pub records: Vec<ComicReleaseRecord>,
    pub rejected: Vec<String>,
}

#[async_trait]
pub trait ComicReleaseSource: Send + Sync {
    async fn fetch_range(
        &self,
        start: NaiveDate,
        end: NaiveDate,
        include_variants: bool,
    ) -> AppResult<ComicBatch>;

    fn name(&self) -> &'static str;

    async fn fetch_for_character(
        &self,
        character: &Character,
        start: NaiveDate,
        end: NaiveDate,
    ) -> AppResult<ComicBatch> {
        let mut batch = self.fetch_range(start, end, true).await?;
        batch
            .records
            .retain(|r| character_matches(&r.characters, character));
        Ok(batch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marvel_domain::{Alias, Alignment, RealName, Status};

    fn character(alias: &str, external_id: Option<&str>) -> Character {
        Character::new(
            Alias::new(alias).unwrap(),
            RealName::new("Someone").unwrap(),
            None,
            Alignment::Hero,
            Status::Active,
            None,
        )
        .with_media(None, external_id.map(str::to_string))
    }

    fn refs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn synced_characters_match_on_external_id_only() {
        let list = refs(&["620", "Spider-Man"]);
        assert!(character_matches(
            &list,
            &character("Spider-Man", Some("620"))
        ));
        assert!(!character_matches(
            &list,
            &character("Spider-Man", Some("622"))
        ));
    }

    #[test]
    fn hand_made_characters_match_on_alias() {
        let list = refs(&["346", "Iron Man"]);
        assert!(character_matches(&list, &character("iron man", None)));
        assert!(!character_matches(&list, &character("Iron Fist", None)));
    }

    #[test]
    fn curated_override_wins_over_seed_date() {
        let movie = CuratedMovie {
            imdb_id: "tt1".into(),
            title: "Future Film".into(),
            release_date: NaiveDate::from_ymd_opt(2027, 5, 1).unwrap(),
            release_date_override: Some(NaiveDate::from_ymd_opt(2027, 7, 4).unwrap()),
            status: ReleaseStatus::Announced,
            characters: vec![],
        };
        let release = movie.to_release();
        assert_eq!(
            release.release_date,
            NaiveDate::from_ymd_opt(2027, 7, 4).unwrap()
        );
        assert_eq!(release.status, ReleaseStatus::Announced);
        assert_eq!(release.imdb_id(), Some("tt1"));
    }

    #[test]
    fn stop_errors_are_key_and_limit() {
        assert!(MetadataError::InvalidKey.stops_run());
        assert!(MetadataError::RateLimited.stops_run());
        assert!(!MetadataError::Transient("x".into()).stops_run());
    }
}
