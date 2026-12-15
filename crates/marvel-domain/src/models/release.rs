use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::enums::{ReleaseKind, ReleaseStatus, SyncState};
use marvel_core::Id;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ComicDetails {
    pub series: Option<String>,
    pub issue_number: Option<String>,
    pub is_variant: bool,
    pub creators: Vec<String>,
    pub price_cents: Option<i32>,
    pub foc_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MovieDetails {
    pub imdb_id: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub rated: Option<String>,
    pub director: Option<String>,
    pub genres: Vec<String>,
    pub imdb_rating: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Release {
    pub id: Id,
    pub kind: ReleaseKind,
    pub title: String,
    pub release_date: NaiveDate,
    pub release_date_override: Option<NaiveDate>,
    pub source: String,
    pub external_id: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
    pub comic: Option<ComicDetails>,
    pub movie: Option<MovieDetails>,
    pub status: ReleaseStatus,
    pub sync_state: SyncState,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub enriched_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Release {
    pub fn new_movie(
        title: String,
        release_date: NaiveDate,
        imdb_id: String,
        source: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Id::new(),
            kind: ReleaseKind::Movie,
            title,
            release_date,
            release_date_override: None,
            source: source.into(),
            external_id: imdb_id.clone(),
            image_url: None,
            description: None,
            comic: None,
            movie: Some(MovieDetails {
                imdb_id: Some(imdb_id),
                ..MovieDetails::default()
            }),
            status: ReleaseStatus::Released,
            sync_state: SyncState::Ok,
            last_seen_at: Some(now),
            enriched_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn new_comic(
        title: String,
        release_date: NaiveDate,
        source: impl Into<String>,
        external_id: String,
        details: ComicDetails,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Id::new(),
            kind: ReleaseKind::Comic,
            title,
            release_date,
            release_date_override: None,
            source: source.into(),
            external_id,
            image_url: None,
            description: None,
            comic: Some(details),
            movie: None,
            status: ReleaseStatus::Released,
            sync_state: SyncState::Ok,
            last_seen_at: Some(now),
            enriched_at: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn imdb_id(&self) -> Option<&str> {
        self.movie.as_ref().and_then(|m| m.imdb_id.as_deref())
    }

    pub fn is_variant(&self) -> bool {
        self.comic.as_ref().is_some_and(|c| c.is_variant)
    }

    pub fn needs_enrichment(&self, now: DateTime<Utc>, max_age: chrono::Duration) -> bool {
        self.kind == ReleaseKind::Movie
            && (self.sync_state == SyncState::Pending
                || self
                    .enriched_at
                    .is_none_or(|enriched| now.signed_duration_since(enriched) >= max_age))
    }

    pub fn date_may_change(&self) -> bool {
        self.status == ReleaseStatus::Announced
    }

    pub fn apply_date(&mut self, candidate: Option<NaiveDate>) -> Option<NaiveDate> {
        if self.release_date_override.is_some() {
            return None;
        }
        match candidate {
            Some(date) if date != self.release_date => {
                let previous = self.release_date;
                self.release_date = date;
                Some(previous)
            }
            _ => None,
        }
    }
}

pub fn titles_match(curated: &str, external: &str) -> bool {
    fn normalize(s: &str) -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    }
    let a = normalize(curated);
    let b = normalize(external);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    a == b || a.contains(&b) || b.contains(&a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn new_movie_uses_imdb_id_as_external_id() {
        let movie = Release::new_movie(
            "Iron Man".into(),
            date(2008, 5, 2),
            "tt0371746".into(),
            "seed",
        );
        assert_eq!(movie.kind, ReleaseKind::Movie);
        assert_eq!(movie.external_id, "tt0371746");
        assert_eq!(movie.imdb_id(), Some("tt0371746"));
        assert!(!movie.is_variant());
    }

    #[test]
    fn enrichment_is_due_when_never_enriched_or_older_than_max_age() {
        let mut movie = Release::new_movie("X".into(), date(2020, 1, 1), "tt1".into(), "seed");
        let now = Utc::now();
        assert!(movie.needs_enrichment(now, chrono::Duration::days(1)));
        movie.enriched_at = Some(now - chrono::Duration::hours(2));
        assert!(!movie.needs_enrichment(now, chrono::Duration::days(1)));
        movie.enriched_at = Some(now - chrono::Duration::days(2));
        assert!(movie.needs_enrichment(now, chrono::Duration::days(1)));
    }

    #[test]
    fn pending_movie_is_due_even_if_recently_enriched() {
        let now = Utc::now();
        let mut movie = Release::new_movie("X".into(), date(2027, 5, 1), "tt1".into(), "seed");
        movie.enriched_at = Some(now);
        assert!(!movie.needs_enrichment(now, chrono::Duration::hours(24)));
        movie.sync_state = SyncState::Pending;
        assert!(movie.needs_enrichment(now, chrono::Duration::hours(24)));
    }

    #[test]
    fn override_pins_the_date() {
        let mut movie = Release::new_movie("X".into(), date(2027, 5, 1), "tt1".into(), "seed");
        movie.release_date_override = Some(date(2027, 5, 1));
        assert_eq!(movie.apply_date(Some(date(2027, 6, 1))), None);
        assert_eq!(movie.release_date, date(2027, 5, 1));
    }

    #[test]
    fn apply_date_reports_the_previous_date() {
        let mut movie = Release::new_movie("X".into(), date(2027, 5, 1), "tt1".into(), "seed");
        assert_eq!(movie.apply_date(None), None);
        assert_eq!(movie.apply_date(Some(date(2027, 5, 1))), None);
        assert_eq!(
            movie.apply_date(Some(date(2027, 7, 4))),
            Some(date(2027, 5, 1))
        );
        assert_eq!(movie.release_date, date(2027, 7, 4));
    }

    #[test]
    fn titles_match_ignores_punctuation_and_case() {
        assert!(titles_match(
            "Guardians of the Galaxy Vol. 2",
            "Guardians of the Galaxy: Vol. 2"
        ));
        assert!(titles_match("Thunderbolts*", "Thunderbolts"));
        assert!(!titles_match("Iron Man", "The Notebook"));
        assert!(!titles_match("", "Iron Man"));
    }
}
