use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use marvel_core::Id;
use marvel_domain::{ReleaseKind, ReleaseStatus, SyncState};

use crate::dtos::CharacterResponse;
use crate::traits::{CharacterRef, DayCount, ReleaseRecord, UpsertStats};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReleaseQueryParams {
    pub start: Option<String>,
    pub end: Option<String>,
    pub kind: Option<String>,
    pub variants: Option<bool>,
    pub q: Option<String>,
    pub character_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseResponse {
    pub id: Id,
    pub kind: ReleaseKind,
    pub title: String,
    pub release_date: NaiveDate,
    pub status: ReleaseStatus,
    pub date_may_change: bool,
    pub source: String,
    pub external_id: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
    pub series: Option<String>,
    pub issue_number: Option<String>,
    pub is_variant: bool,
    pub creators: Vec<String>,
    pub price_cents: Option<i32>,
    pub foc_date: Option<NaiveDate>,
    pub imdb_id: Option<String>,
    pub imdb_url: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub rated: Option<String>,
    pub director: Option<String>,
    pub genres: Vec<String>,
    pub imdb_rating: Option<f64>,
    pub sync_state: SyncState,
    pub enriched_at: Option<DateTime<Utc>>,
    pub characters: Vec<CharacterRef>,
    pub previous_date: Option<NaiveDate>,
}

impl From<ReleaseRecord> for ReleaseResponse {
    fn from(record: ReleaseRecord) -> Self {
        let r = record.release;
        let date_may_change = r.date_may_change();
        let comic = r.comic.unwrap_or_default();
        let movie = r.movie.unwrap_or_default();
        let imdb_url = movie
            .imdb_id
            .as_ref()
            .map(|id| format!("https://www.imdb.com/title/{}/", id));
        Self {
            id: r.id,
            kind: r.kind,
            title: r.title,
            release_date: r.release_date,
            status: r.status,
            date_may_change,
            source: r.source,
            external_id: r.external_id,
            image_url: r.image_url,
            description: r.description,
            series: comic.series,
            issue_number: comic.issue_number,
            is_variant: comic.is_variant,
            creators: comic.creators,
            price_cents: comic.price_cents,
            foc_date: comic.foc_date,
            imdb_id: movie.imdb_id,
            imdb_url,
            runtime_minutes: movie.runtime_minutes,
            rated: movie.rated,
            director: movie.director,
            genres: movie.genres,
            imdb_rating: movie.imdb_rating,
            sync_state: r.sync_state,
            enriched_at: r.enriched_at,
            characters: record.characters,
            previous_date: record.previous_date,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseListResponse {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub kind: String,
    pub variants: bool,
    pub count: usize,
    pub truncated: bool,
    pub releases: Vec<ReleaseResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseSummaryResponse {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub kind: String,
    pub variants: bool,
    pub total: u64,
    pub days: Vec<DayCount>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReleaseTagSummary {
    pub created: u64,
    pub reused: u64,
    pub tagged: u64,
    pub omdb_calls: u64,
    pub failed: bool,
    pub message: Option<String>,
}

impl ReleaseTagSummary {
    pub fn from_stats(stats: UpsertStats, omdb_calls: u64) -> Self {
        Self {
            created: stats.created,
            reused: stats.reused + stats.updated,
            tagged: stats.tagged,
            omdb_calls,
            failed: false,
            message: None,
        }
    }

    pub fn failure(message: impl Into<String>) -> Self {
        Self {
            failed: true,
            message: Some(message.into()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSyncResponse {
    #[serde(flatten)]
    pub character: CharacterResponse,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub releases: Option<ReleaseTagSummary>,
}
