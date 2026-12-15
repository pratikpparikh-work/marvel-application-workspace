use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use marvel_core::{AppError, AppResult, Id};
use marvel_domain::{titles_match, Character, Release, ReleaseKind, SyncState};

use crate::dtos::ReleaseTagSummary;
use crate::external::releases::{
    ComicReleaseSource, MetadataError, MovieCandidate, MovieCatalog, MovieMetadata,
    MovieMetadataClient,
};
use crate::traits::{ReleaseRepository, UpsertMode};

pub const MAX_COMIC_WINDOW_DAYS: i64 = 400;

#[derive(Debug, Clone)]
pub struct ReleaseSyncSettings {
    pub enrich_max_age: chrono::Duration,
    pub window_back: chrono::Duration,
    pub window_ahead: chrono::Duration,
}

impl Default for ReleaseSyncSettings {
    fn default() -> Self {
        Self {
            enrich_max_age: chrono::Duration::hours(24),
            window_back: chrono::Duration::weeks(8),
            window_ahead: chrono::Duration::weeks(26),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EnrichOptions {
    pub imdb_id: Option<String>,
    pub force: bool,
    pub delay_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SyncOutcome {
    #[default]
    Success,
    Partial,
    Failed,
    Skipped,
    AlreadyRunning,
}

impl SyncOutcome {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Success | Self::Skipped | Self::AlreadyRunning => 0,
            Self::Partial => 2,
            Self::Failed => 1,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncReport {
    pub kind: String,
    pub outcome: SyncOutcome,
    pub total: u64,
    pub created: u64,
    pub updated: u64,
    pub enriched: u64,
    pub skipped: u64,
    pub pending: u64,
    pub needs_review: u64,
    pub failed: u64,
    pub tagged: u64,
    pub omdb_calls: u64,
    pub messages: Vec<String>,
}

impl SyncReport {
    fn new(kind: &str) -> Self {
        Self {
            kind: kind.to_string(),
            ..Self::default()
        }
    }

    fn finish(mut self) -> Self {
        if self.outcome == SyncOutcome::Skipped || self.outcome == SyncOutcome::AlreadyRunning {
            return self;
        }
        let problems = self.failed + self.pending;
        self.outcome = if problems == 0 {
            SyncOutcome::Success
        } else if self.enriched + self.created + self.updated > 0 {
            SyncOutcome::Partial
        } else {
            SyncOutcome::Failed
        };
        self
    }
}

#[derive(Clone)]
pub struct ReleaseSyncService {
    repo: Arc<dyn ReleaseRepository>,
    catalog: Arc<dyn MovieCatalog>,
    metadata: Option<Arc<dyn MovieMetadataClient>>,
    comics: Option<Arc<dyn ComicReleaseSource>>,
    settings: ReleaseSyncSettings,
}

pub fn apply_metadata(release: &mut Release, meta: &MovieMetadata) -> Option<NaiveDate> {
    let title_ok = titles_match(&release.title, &meta.title);
    if !title_ok {
        release.sync_state = SyncState::NeedsReview;
    } else {
        release.sync_state = SyncState::Ok;
    }
    let previous = release.apply_date(meta.released);
    if meta.poster_url.is_some() {
        release.image_url = meta.poster_url.clone();
    }
    if meta.plot.is_some() {
        release.description = meta.plot.clone();
    }
    let movie = release.movie.get_or_insert_with(Default::default);
    movie.runtime_minutes = meta.runtime_minutes.or(movie.runtime_minutes);
    movie.rated = meta.rated.clone().or(movie.rated.take());
    movie.director = meta.director.clone().or(movie.director.take());
    if !meta.genres.is_empty() {
        movie.genres = meta.genres.clone();
    }
    movie.imdb_rating = meta.imdb_rating.or(movie.imdb_rating);
    release.enriched_at = Some(Utc::now());
    previous
}

impl ReleaseSyncService {
    pub fn new(
        repo: Arc<dyn ReleaseRepository>,
        catalog: Arc<dyn MovieCatalog>,
        metadata: Option<Arc<dyn MovieMetadataClient>>,
        comics: Option<Arc<dyn ComicReleaseSource>>,
        settings: ReleaseSyncSettings,
    ) -> Self {
        Self {
            repo,
            catalog,
            metadata,
            comics,
            settings,
        }
    }

    pub fn metadata_configured(&self) -> bool {
        self.metadata.is_some()
    }

    fn db(e: impl std::fmt::Display) -> AppError {
        AppError::database(e.to_string())
    }

    pub async fn enrich_movies(&self, options: &EnrichOptions) -> AppResult<SyncReport> {
        let mut report = SyncReport::new("movies");
        let mut catalog = self.catalog.load()?;
        if let Some(imdb_id) = &options.imdb_id {
            catalog.retain(|m| &m.imdb_id == imdb_id);
            if catalog.is_empty() {
                return Err(AppError::not_found(format!(
                    "{} is not in the curated movie list",
                    imdb_id
                )));
            }
        }
        report.total = catalog.len() as u64;

        let releases: Vec<Release> = catalog.iter().map(|m| m.to_release()).collect();
        let (upserted, stats) = self
            .repo
            .upsert(&releases, UpsertMode::Refresh, None)
            .await
            .map_err(Self::db)?;
        report.created = stats.created;
        report.updated = stats.updated;
        report.tagged += self.backfill_from_appearances().await?;

        let refs: HashMap<&str, &Vec<String>> = catalog
            .iter()
            .map(|m| (m.imdb_id.as_str(), &m.characters))
            .collect();
        for item in &upserted {
            if let Some(list) = item.release.imdb_id().and_then(|id| refs.get(id)) {
                report.tagged += self
                    .repo
                    .tag_by_character_refs(&item.release.id, list)
                    .await
                    .map_err(Self::db)?;
            }
        }

        let Some(client) = self.metadata.clone() else {
            tracing::warn!("OMDb key not configured; movie enrichment skipped");
            report.skipped = report.total;
            report.outcome = SyncOutcome::Skipped;
            report
                .messages
                .push("OMDb key not configured; seed data kept, enrichment skipped".into());
            return Ok(report);
        };

        let now = Utc::now();
        let due: Vec<Release> = upserted
            .into_iter()
            .map(|u| u.release)
            .filter(|r| options.force || r.needs_enrichment(now, self.settings.enrich_max_age))
            .collect();
        report.skipped = report.total - due.len() as u64;

        let mut stop: Option<MetadataError> = None;
        let mut pending: Vec<Id> = Vec::new();
        for (index, mut release) in due.into_iter().enumerate() {
            if stop.is_some() {
                pending.push(release.id);
                continue;
            }
            if index > 0 && options.delay_seconds > 0 {
                tokio::time::sleep(Duration::from_secs(options.delay_seconds)).await;
            }
            let imdb_id = release.imdb_id().unwrap_or_default().to_string();
            report.omdb_calls += 1;
            match client.fetch_by_imdb_id(&imdb_id).await {
                Ok(meta) => {
                    let previous = apply_metadata(&mut release, &meta);
                    if release.sync_state == SyncState::NeedsReview {
                        report.needs_review += 1;
                        report.messages.push(format!(
                            "{}: OMDb title '{}' differs from '{}', flagged for review",
                            imdb_id, meta.title, release.title
                        ));
                    }
                    self.repo
                        .save_enrichment(&release, previous)
                        .await
                        .map_err(Self::db)?;
                    report.enriched += 1;
                }
                Err(MetadataError::NotFound(m)) => {
                    release.sync_state = SyncState::NeedsReview;
                    release.enriched_at = Some(Utc::now());
                    self.repo
                        .save_enrichment(&release, None)
                        .await
                        .map_err(Self::db)?;
                    report.needs_review += 1;
                    report.failed += 1;
                    report.messages.push(format!("{}: {}", imdb_id, m));
                }
                Err(e) if e.stops_run() => {
                    tracing::error!(error = %e, "stopping movie enrichment");
                    report.messages.push(e.to_string());
                    pending.push(release.id);
                    stop = Some(e);
                }
                Err(e) => {
                    tracing::warn!(imdb_id = %imdb_id, error = %e, "movie enrichment failed");
                    report.messages.push(format!("{}: {}", imdb_id, e));
                    pending.push(release.id);
                }
            }
        }
        if !pending.is_empty() {
            self.repo
                .mark_sync_state(&pending, SyncState::Pending)
                .await
                .map_err(Self::db)?;
        }
        report.pending = pending.len() as u64;
        if matches!(stop, Some(MetadataError::InvalidKey)) {
            report.outcome = SyncOutcome::Failed;
            return Ok(report);
        }
        Ok(report.finish())
    }

    pub fn comics_configured(&self) -> bool {
        self.comics.is_some()
    }

    pub fn default_window(&self, today: NaiveDate) -> (NaiveDate, NaiveDate) {
        (
            today - self.settings.window_back,
            today + self.settings.window_ahead,
        )
    }

    pub async fn backfill_from_appearances(&self) -> AppResult<u64> {
        self.repo.tag_from_appearances().await.map_err(Self::db)
    }

    pub async fn sync_comics(
        &self,
        start: Option<NaiveDate>,
        end: Option<NaiveDate>,
    ) -> AppResult<SyncReport> {
        let mut report = SyncReport::new("comics");
        let (default_start, default_end) = self.default_window(Utc::now().date_naive());
        let start = start.unwrap_or(default_start);
        let end = end.unwrap_or(default_end);
        if start > end {
            return Err(AppError::validation("start must be on or before end"));
        }
        if (end - start).num_days() > MAX_COMIC_WINDOW_DAYS {
            return Err(AppError::validation(format!(
                "comic sync window is limited to {} days",
                MAX_COMIC_WINDOW_DAYS
            )));
        }
        let Some(source) = self.comics.clone() else {
            report.outcome = SyncOutcome::Skipped;
            report
                .messages
                .push("No comic source configured; comic sync skipped".into());
            return Ok(report);
        };

        let batch = source.fetch_range(start, end, true).await?;
        report.total = (batch.records.len() + batch.rejected.len()) as u64;
        report.failed = batch.rejected.len() as u64;
        for rejected in &batch.rejected {
            tracing::warn!(source = source.name(), "{}", rejected);
        }
        report.messages.extend(batch.rejected.iter().cloned());

        let releases: Vec<Release> = batch
            .records
            .iter()
            .map(|r| r.to_release(source.name()))
            .collect();
        let (upserted, stats) = self
            .repo
            .upsert(&releases, UpsertMode::Refresh, None)
            .await
            .map_err(Self::db)?;
        report.created = stats.created;
        report.updated = stats.updated;

        let refs: HashMap<&str, &Vec<String>> = batch
            .records
            .iter()
            .map(|r| (r.external_id.as_str(), &r.characters))
            .collect();
        for item in &upserted {
            if let Some(list) = refs.get(item.release.external_id.as_str()) {
                report.tagged += self
                    .repo
                    .tag_by_character_refs(&item.release.id, list)
                    .await
                    .map_err(Self::db)?;
            }
        }
        report.tagged += self.backfill_from_appearances().await?;
        Ok(report.finish())
    }

    pub async fn sync_for_character(&self, character: &Character) -> ReleaseTagSummary {
        match self.try_sync_for_character(character).await {
            Ok(summary) => summary,
            Err(e) => {
                tracing::warn!(
                    character = %character.alias.as_str(),
                    error = %e,
                    "release lookup failed; character sync kept"
                );
                ReleaseTagSummary::failure(e.to_string())
            }
        }
    }

    async fn try_sync_for_character(&self, character: &Character) -> AppResult<ReleaseTagSummary> {
        let catalog = self.catalog.load()?;
        let movies: Vec<_> = catalog.iter().filter(|m| m.matches(character)).collect();
        let mut messages = Vec::new();

        let imdb_ids: Vec<String> = movies.iter().map(|m| m.imdb_id.clone()).collect();
        let existing: HashMap<String, Release> = self
            .repo
            .find_by_imdb_ids(&imdb_ids)
            .await
            .map_err(Self::db)?
            .into_iter()
            .filter_map(|r| r.imdb_id().map(|id| (id.to_string(), r.clone())))
            .collect();

        let now = Utc::now();
        let mut omdb_calls = 0u64;
        let mut new_releases: Vec<Release> = Vec::new();
        let mut refreshed: Vec<(Release, Option<NaiveDate>)> = Vec::new();
        let mut stop = false;
        for movie in &movies {
            let current = existing.get(&movie.imdb_id).cloned();
            let mut release = current.clone().unwrap_or_else(|| movie.to_release());
            let due = release.needs_enrichment(now, self.settings.enrich_max_age);
            if due && !stop {
                if let Some(client) = &self.metadata {
                    omdb_calls += 1;
                    match client.fetch_by_imdb_id(&movie.imdb_id).await {
                        Ok(meta) => {
                            let previous = apply_metadata(&mut release, &meta);
                            if current.is_some() {
                                refreshed.push((release.clone(), previous));
                            }
                        }
                        Err(e) => {
                            stop = e.stops_run();
                            messages.push(format!("{}: {}", movie.imdb_id, e));
                        }
                    }
                }
            }
            new_releases.push(release);
        }

        if let Some(source) = &self.comics {
            let today = now.date_naive();
            let start = today - self.settings.window_back;
            let end = today + self.settings.window_ahead;
            match source.fetch_for_character(character, start, end).await {
                Ok(batch) => {
                    new_releases.extend(batch.records.iter().map(|r| r.to_release(source.name())))
                }
                Err(e) => messages.push(format!("comics: {}", e)),
            }
        }

        let (_, stats) = self
            .repo
            .upsert(&new_releases, UpsertMode::Reuse, Some(character.id))
            .await
            .map_err(Self::db)?;
        for (release, previous) in &refreshed {
            self.repo
                .save_enrichment(release, *previous)
                .await
                .map_err(Self::db)?;
        }
        let mut summary = ReleaseTagSummary::from_stats(stats, omdb_calls);
        if !messages.is_empty() {
            summary.message = Some(messages.join("; "));
        }
        Ok(summary)
    }

    pub async fn discover(&self, year: i32) -> AppResult<Vec<MovieCandidate>> {
        let client = self
            .metadata
            .clone()
            .ok_or_else(|| AppError::validation("OMDb key not configured"))?;
        let known: Vec<String> = self
            .catalog
            .load()?
            .into_iter()
            .map(|m| m.imdb_id)
            .collect();
        let mut candidates = client.search("marvel", Some(year)).await?;
        for c in &mut candidates {
            c.in_catalog = known.contains(&c.imdb_id);
        }
        Ok(candidates)
    }

    pub fn kind_label(kind: ReleaseKind) -> &'static str {
        kind.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie() -> Release {
        Release::new_movie(
            "Guardians of the Galaxy Vol. 2".into(),
            NaiveDate::from_ymd_opt(2017, 5, 1).unwrap(),
            "tt3896198".into(),
            "seed",
        )
    }

    fn meta(title: &str) -> MovieMetadata {
        MovieMetadata {
            imdb_id: "tt3896198".into(),
            title: title.into(),
            released: NaiveDate::from_ymd_opt(2017, 5, 5),
            runtime_minutes: Some(136),
            rated: Some("PG-13".into()),
            director: Some("James Gunn".into()),
            genres: vec!["Action".into(), "Adventure".into()],
            plot: Some("Plot".into()),
            poster_url: Some("https://example.com/p.jpg".into()),
            imdb_rating: Some(7.6),
        }
    }

    #[test]
    fn metadata_fills_details_and_moves_date() {
        let mut release = movie();
        let previous = apply_metadata(&mut release, &meta("Guardians of the Galaxy: Vol. 2"));
        assert_eq!(previous, NaiveDate::from_ymd_opt(2017, 5, 1));
        assert_eq!(
            release.release_date,
            NaiveDate::from_ymd_opt(2017, 5, 5).unwrap()
        );
        assert_eq!(release.sync_state, SyncState::Ok);
        let m = release.movie.unwrap();
        assert_eq!(m.runtime_minutes, Some(136));
        assert_eq!(m.imdb_rating, Some(7.6));
        assert!(release.enriched_at.is_some());
    }

    #[test]
    fn different_title_flags_review_and_keeps_curated_title() {
        let mut release = movie();
        apply_metadata(&mut release, &meta("The Notebook"));
        assert_eq!(release.sync_state, SyncState::NeedsReview);
        assert_eq!(release.title, "Guardians of the Galaxy Vol. 2");
    }

    #[test]
    fn missing_date_keeps_current_date() {
        let mut release = movie();
        let mut m = meta("Guardians of the Galaxy Vol. 2");
        m.released = None;
        assert_eq!(apply_metadata(&mut release, &m), None);
        assert_eq!(
            release.release_date,
            NaiveDate::from_ymd_opt(2017, 5, 1).unwrap()
        );
    }

    #[test]
    fn outcome_reflects_failures() {
        let mut r = SyncReport::new("movies");
        r.enriched = 3;
        assert_eq!(r.clone().finish().outcome, SyncOutcome::Success);
        r.pending = 1;
        assert_eq!(r.clone().finish().outcome, SyncOutcome::Partial);
        r.enriched = 0;
        assert_eq!(r.finish().outcome, SyncOutcome::Failed);
        assert_eq!(SyncOutcome::Partial.exit_code(), 2);
        assert_eq!(SyncOutcome::Failed.exit_code(), 1);
    }
}
