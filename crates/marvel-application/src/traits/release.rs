use async_trait::async_trait;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use marvel_core::Id;
use marvel_domain::{Release, ReleaseKind, SyncState};

use crate::traits::RepositoryError;

#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseFilter {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub kind: Option<ReleaseKind>,
    pub include_variants: bool,
    pub include_cancelled: bool,
    pub query: Option<String>,
    pub character_id: Option<Id>,
    pub limit: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharacterRef {
    pub id: Id,
    pub alias: String,
}

#[derive(Debug, Clone)]
pub struct ReleaseRecord {
    pub release: Release,
    pub characters: Vec<CharacterRef>,
    pub previous_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunCounts {
    pub total: u64,
    pub created: u64,
    pub updated: u64,
    pub failed: u64,
    pub pending: u64,
    pub omdb_calls: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncRunRecord {
    pub id: Id,
    pub kind: String,
    pub status: String,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(flatten)]
    pub counts: RunCounts,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayCount {
    pub date: NaiveDate,
    pub comics: u64,
    pub movies: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpsertStats {
    pub created: u64,
    pub updated: u64,
    pub reused: u64,
    pub tagged: u64,
}

impl UpsertStats {
    pub fn add(&mut self, other: UpsertStats) {
        self.created += other.created;
        self.updated += other.updated;
        self.reused += other.reused;
        self.tagged += other.tagged;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpsertMode {
    Refresh,
    Reuse,
}

#[derive(Debug, Clone)]
pub struct UpsertedRelease {
    pub release: Release,
    pub created: bool,
}

#[async_trait]
pub trait ReleaseRepository: Send + Sync {
    async fn list(&self, filter: &ReleaseFilter) -> Result<Vec<ReleaseRecord>, RepositoryError>;
    async fn summary(&self, filter: &ReleaseFilter) -> Result<Vec<DayCount>, RepositoryError>;
    async fn find_by_id(&self, id: &Id) -> Result<Option<ReleaseRecord>, RepositoryError>;
    async fn find_by_imdb_ids(&self, imdb_ids: &[String]) -> Result<Vec<Release>, RepositoryError>;
    async fn upsert(
        &self,
        releases: &[Release],
        mode: UpsertMode,
        tag_character: Option<Id>,
    ) -> Result<(Vec<UpsertedRelease>, UpsertStats), RepositoryError>;
    async fn save_enrichment(
        &self,
        release: &Release,
        previous_date: Option<NaiveDate>,
    ) -> Result<(), RepositoryError>;
    async fn mark_sync_state(&self, ids: &[Id], state: SyncState) -> Result<(), RepositoryError>;
    async fn tag_by_character_refs(
        &self,
        release_id: &Id,
        refs: &[String],
    ) -> Result<u64, RepositoryError>;
    async fn tag_from_appearances(&self) -> Result<u64, RepositoryError>;
    async fn begin_sync_run(
        &self,
        kind: &str,
        abandon_after: chrono::Duration,
    ) -> Result<Option<Id>, RepositoryError>;
    async fn finish_sync_run(
        &self,
        id: &Id,
        status: &str,
        counts: RunCounts,
        messages: &[String],
    ) -> Result<(), RepositoryError>;
    async fn recent_sync_runs(&self, limit: u32) -> Result<Vec<SyncRunRecord>, RepositoryError>;
    async fn api_calls_today(&self, service: &str) -> Result<u64, RepositoryError>;
    async fn add_api_calls(&self, service: &str, calls: u64) -> Result<(), RepositoryError>;
    async fn mark_stale(
        &self,
        kind: ReleaseKind,
        source: &str,
        window: (NaiveDate, NaiveDate),
        not_seen_since: chrono::DateTime<chrono::Utc>,
    ) -> Result<u64, RepositoryError>;
    async fn count_in_range(
        &self,
        kind: ReleaseKind,
        source: &str,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<u64, RepositoryError>;
    async fn find_likely_duplicate(&self, release: &Release)
        -> Result<Option<Id>, RepositoryError>;
}
