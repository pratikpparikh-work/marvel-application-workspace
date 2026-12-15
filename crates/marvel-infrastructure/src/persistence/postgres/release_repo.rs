use std::sync::Arc;

use async_trait::async_trait;
use chrono::NaiveDate;
use laravel::db::{AssertSqlSafe, Query};

use marvel_application::{
    CharacterRef, DayCount, ReleaseFilter, ReleaseRecord, ReleaseRepository, RepositoryError,
    UpsertMode, UpsertStats, UpsertedRelease,
};
use marvel_core::Id;
use marvel_domain::{ComicDetails, MovieDetails, Release, ReleaseKind, SyncState};

use crate::persistence::models::{
    DayCountRow, ReleaseRow, UpsertReturnRow, from_civil_date, to_chrono, to_civil_date,
};
use crate::persistence::postgres::Database;

pub(crate) const TAG_FROM_APPEARANCES_SQL: &str = "INSERT INTO release_characters (release_id, character_id) \
     SELECT DISTINCT r.id, a.character_id FROM appearances a \
     JOIN releases r ON lower(trim(r.title)) = lower(trim(a.title)) \
      AND ((a.media_type = 'film' AND r.kind = 'movie') OR (a.media_type = 'comic' AND r.kind = 'comic')) \
     ON CONFLICT DO NOTHING";

const RELEASE_COLUMNS: &str = r#"
    r.id, r.kind, r.title, r.release_date, r.release_date_override, r.source, r.external_id,
    r.image_url, r.description, r.series, r.issue_number, r.is_variant,
    to_jsonb(r.creators) AS creators, r.price_cents, r.foc_date, r.runtime_minutes, r.rated,
    r.director, to_jsonb(r.genres) AS genres, r.imdb_rating::float8 AS imdb_rating, r.status,
    r.sync_state, r.last_seen_at, r.enriched_at, r.created_at, r.updated_at, r.imdb_id,
    COALESCE((
        SELECT jsonb_agg(jsonb_build_object('id', c.id, 'alias', c.alias) ORDER BY c.alias)
        FROM release_characters rc JOIN characters c ON c.id = rc.character_id
        WHERE rc.release_id = r.id
    ), '[]'::jsonb) AS characters
"#;

const INSERT_COLUMNS: &str = r#"
INSERT INTO releases (
    kind, title, release_date, release_date_override, source, external_id, image_url,
    description, series, issue_number, is_variant, creators, price_cents, foc_date,
    runtime_minutes, rated, director, genres, imdb_rating, status, sync_state, last_seen_at,
    imdb_id
) VALUES (
    $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11,
    ARRAY(SELECT jsonb_array_elements_text(($12::text)::jsonb)), $13, $14, $15, $16, $17,
    ARRAY(SELECT jsonb_array_elements_text(($18::text)::jsonb)), $19::numeric, $20, $21, now(),
    $22
)
"#;

const MOVIE_REFRESH: &str = r#"
ON CONFLICT (imdb_id) DO UPDATE SET
    title = CASE WHEN releases.sync_state = 'needs_review' THEN releases.title ELSE EXCLUDED.title END,
    release_date_override = EXCLUDED.release_date_override,
    release_date = CASE
        WHEN EXCLUDED.release_date_override IS NOT NULL THEN EXCLUDED.release_date_override
        WHEN releases.enriched_at IS NULL THEN EXCLUDED.release_date
        ELSE releases.release_date
    END,
    status = EXCLUDED.status,
    last_seen_at = now(),
    updated_at = now()
RETURNING id, (xmax = 0) AS inserted
"#;

const COMIC_REFRESH: &str = r#"
ON CONFLICT (source, external_id) DO UPDATE SET
    title = EXCLUDED.title,
    release_date = EXCLUDED.release_date,
    image_url = COALESCE(EXCLUDED.image_url, releases.image_url),
    description = COALESCE(EXCLUDED.description, releases.description),
    series = EXCLUDED.series,
    issue_number = EXCLUDED.issue_number,
    is_variant = EXCLUDED.is_variant,
    creators = EXCLUDED.creators,
    price_cents = EXCLUDED.price_cents,
    foc_date = EXCLUDED.foc_date,
    status = EXCLUDED.status,
    sync_state = CASE WHEN releases.sync_state = 'stale' THEN 'ok' ELSE releases.sync_state END,
    last_seen_at = now(),
    updated_at = now()
RETURNING id, (xmax = 0) AS inserted
"#;

const MOVIE_REUSE: &str = r#"
ON CONFLICT (imdb_id) DO UPDATE SET last_seen_at = now()
RETURNING id, (xmax = 0) AS inserted
"#;

const COMIC_REUSE: &str = r#"
ON CONFLICT (source, external_id) DO UPDATE SET last_seen_at = now()
RETURNING id, (xmax = 0) AS inserted
"#;

const TAG_SQL: &str = "INSERT INTO release_characters (release_id, character_id) VALUES ($1, $2) ON CONFLICT DO NOTHING";

const TAG_BY_REFS_SQL: &str = r#"
INSERT INTO release_characters (release_id, character_id)
SELECT $1, c.id FROM characters c
WHERE c.external_id IN (SELECT jsonb_array_elements_text(($2::text)::jsonb))
   OR (c.external_id IS NULL AND lower(c.alias) IN (
        SELECT lower(x) FROM jsonb_array_elements_text(($2::text)::jsonb) AS x
   ))
ON CONFLICT DO NOTHING
"#;

pub struct PostgresReleaseRepository {
    _pool: Arc<Database>,
}

fn db_err(e: impl std::fmt::Display) -> RepositoryError {
    RepositoryError::Database(e.to_string())
}

fn json_list(values: &[String]) -> String {
    serde_json::to_string(values).unwrap_or_else(|_| "[]".to_string())
}

pub(crate) fn row_to_record(row: ReleaseRow) -> Result<ReleaseRecord, RepositoryError> {
    let kind: ReleaseKind = row.kind.parse().map_err(RepositoryError::Database)?;
    let comic = (kind == ReleaseKind::Comic).then(|| ComicDetails {
        series: row.series,
        issue_number: row.issue_number,
        is_variant: row.is_variant,
        creators: row.creators.0,
        price_cents: row.price_cents,
        foc_date: row.foc_date.map(from_civil_date),
    });
    let movie = (kind == ReleaseKind::Movie).then_some(MovieDetails {
        imdb_id: row.imdb_id,
        runtime_minutes: row.runtime_minutes,
        rated: row.rated,
        director: row.director,
        genres: row.genres.0,
        imdb_rating: row.imdb_rating,
    });
    let release = Release {
        id: Id::from_uuid(row.id),
        kind,
        title: row.title,
        release_date: from_civil_date(row.release_date),
        release_date_override: row.release_date_override.map(from_civil_date),
        source: row.source,
        external_id: row.external_id,
        image_url: row.image_url,
        description: row.description,
        comic,
        movie,
        status: row.status.parse().map_err(RepositoryError::Database)?,
        sync_state: row.sync_state.parse().map_err(RepositoryError::Database)?,
        last_seen_at: row.last_seen_at.map(to_chrono),
        enriched_at: row.enriched_at.map(to_chrono),
        created_at: to_chrono(row.created_at),
        updated_at: to_chrono(row.updated_at),
    };
    let characters = row
        .characters
        .0
        .into_iter()
        .map(|c| CharacterRef {
            id: Id::from_uuid(c.id),
            alias: c.alias,
        })
        .collect();
    Ok(ReleaseRecord {
        release,
        characters,
    })
}

struct Where {
    clauses: Vec<String>,
    next: usize,
}

impl Where {
    fn placeholder(&mut self) -> String {
        let p = format!("${}", self.next);
        self.next += 1;
        p
    }
}

fn filter_query(
    conn: &laravel::db::Connection,
    head: &str,
    tail: &str,
    filter: &ReleaseFilter,
) -> Query<'static> {
    let mut w = Where {
        clauses: Vec::new(),
        next: 1,
    };
    let p_start = w.placeholder();
    let p_end = w.placeholder();
    w.clauses
        .push(format!("r.release_date BETWEEN {} AND {}", p_start, p_end));
    if filter.kind.is_some() {
        let p = w.placeholder();
        w.clauses.push(format!("r.kind = {}", p));
    }
    if !filter.include_variants {
        w.clauses.push("NOT r.is_variant".to_string());
    }
    if !filter.include_cancelled {
        w.clauses.push("r.status <> 'cancelled'".to_string());
    }
    if filter.query.is_some() {
        let p = w.placeholder();
        w.clauses.push(format!(
            "(r.title ILIKE '%' || {p} || '%' OR r.series ILIKE '%' || {p} || '%')"
        ));
    }
    if filter.character_id.is_some() {
        let p = w.placeholder();
        w.clauses.push(format!(
            "EXISTS (SELECT 1 FROM release_characters f WHERE f.release_id = r.id AND f.character_id = {})",
            p
        ));
    }
    let sql = format!("{} WHERE {} {}", head, w.clauses.join(" AND "), tail);
    let mut query = conn
        .query(AssertSqlSafe(sql))
        .bind(to_civil_date(filter.start))
        .bind(to_civil_date(filter.end));
    if let Some(kind) = filter.kind {
        query = query.bind(kind.as_str().to_string());
    }
    if let Some(q) = &filter.query {
        let escaped = q
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        query = query.bind(escaped);
    }
    if let Some(id) = filter.character_id {
        query = query.bind(id.as_uuid());
    }
    query
}

impl PostgresReleaseRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn connection() -> Result<laravel::db::Connection, RepositoryError> {
        laravel::db::connection("default").map_err(db_err)
    }

    async fn find_by_ids(ids: &[Id]) -> Result<Vec<ReleaseRecord>, RepositoryError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids_json =
            serde_json::to_string(&ids.iter().map(|i| i.to_string()).collect::<Vec<_>>())
                .map_err(|e| RepositoryError::Serialization(e.to_string()))?;
        let sql = format!(
            "SELECT {} FROM releases r WHERE r.id IN (SELECT jsonb_array_elements_text(($1::text)::jsonb)::uuid)",
            RELEASE_COLUMNS
        );
        let rows: Vec<ReleaseRow> = Self::connection()?
            .query(AssertSqlSafe(sql))
            .bind(ids_json)
            .select_as()
            .await
            .map_err(db_err)?;
        rows.into_iter().map(row_to_record).collect()
    }
}

fn bind_release<'c>(query: Query<'c>, release: &Release) -> Query<'c> {
    let comic = release.comic.clone().unwrap_or_default();
    let movie = release.movie.clone().unwrap_or_default();
    let imdb_id = match release.kind {
        ReleaseKind::Movie => movie.imdb_id.clone(),
        ReleaseKind::Comic => None,
    };
    query
        .bind(release.kind.as_str().to_string())
        .bind(release.title.clone())
        .bind(to_civil_date(release.release_date))
        .bind(release.release_date_override.map(to_civil_date))
        .bind(release.source.clone())
        .bind(release.external_id.clone())
        .bind(release.image_url.clone())
        .bind(release.description.clone())
        .bind(comic.series)
        .bind(comic.issue_number)
        .bind(comic.is_variant)
        .bind(json_list(&comic.creators))
        .bind(comic.price_cents)
        .bind(comic.foc_date.map(to_civil_date))
        .bind(movie.runtime_minutes)
        .bind(movie.rated)
        .bind(movie.director)
        .bind(json_list(&movie.genres))
        .bind(movie.imdb_rating)
        .bind(release.status.as_str().to_string())
        .bind(release.sync_state.as_str().to_string())
        .bind(imdb_id)
}

#[async_trait]
impl ReleaseRepository for PostgresReleaseRepository {
    async fn list(&self, filter: &ReleaseFilter) -> Result<Vec<ReleaseRecord>, RepositoryError> {
        let conn = Self::connection()?;
        let head = format!("SELECT {} FROM releases r", RELEASE_COLUMNS);
        let tail = format!(
            "ORDER BY r.release_date, r.kind, r.title, r.id LIMIT {}",
            filter.limit.max(1)
        );
        let rows: Vec<ReleaseRow> = filter_query(&conn, &head, &tail, filter)
            .select_as()
            .await
            .map_err(db_err)?;
        rows.into_iter().map(row_to_record).collect()
    }

    async fn summary(&self, filter: &ReleaseFilter) -> Result<Vec<DayCount>, RepositoryError> {
        let conn = Self::connection()?;
        let head = "SELECT r.release_date, \
                    count(*) FILTER (WHERE r.kind = 'comic') AS comics, \
                    count(*) FILTER (WHERE r.kind = 'movie') AS movies \
                    FROM releases r";
        let rows: Vec<DayCountRow> = filter_query(
            &conn,
            head,
            "GROUP BY r.release_date ORDER BY r.release_date",
            filter,
        )
        .select_as()
        .await
        .map_err(db_err)?;
        Ok(rows
            .into_iter()
            .map(|r| DayCount {
                date: from_civil_date(r.release_date),
                comics: r.comics.max(0) as u64,
                movies: r.movies.max(0) as u64,
            })
            .collect())
    }

    async fn find_by_id(&self, id: &Id) -> Result<Option<ReleaseRecord>, RepositoryError> {
        Ok(Self::find_by_ids(&[*id]).await?.into_iter().next())
    }

    async fn find_by_imdb_ids(&self, imdb_ids: &[String]) -> Result<Vec<Release>, RepositoryError> {
        if imdb_ids.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT {} FROM releases r WHERE r.imdb_id IN (SELECT jsonb_array_elements_text(($1::text)::jsonb)) ORDER BY r.release_date",
            RELEASE_COLUMNS
        );
        let rows: Vec<ReleaseRow> = Self::connection()?
            .query(AssertSqlSafe(sql))
            .bind(json_list(imdb_ids))
            .select_as()
            .await
            .map_err(db_err)?;
        rows.into_iter()
            .map(|r| row_to_record(r).map(|rec| rec.release))
            .collect()
    }

    async fn upsert(
        &self,
        releases: &[Release],
        mode: UpsertMode,
        tag_character: Option<Id>,
    ) -> Result<(Vec<UpsertedRelease>, UpsertStats), RepositoryError> {
        let mut stats = UpsertStats::default();
        if releases.is_empty() {
            return Ok((Vec::new(), stats));
        }
        let conn = Self::connection()?;
        let mut tx = conn.begin().await.map_err(db_err)?;
        let mut results: Vec<(Id, bool)> = Vec::with_capacity(releases.len());
        for release in releases {
            let conflict = match (release.kind, mode) {
                (ReleaseKind::Movie, UpsertMode::Refresh) => MOVIE_REFRESH,
                (ReleaseKind::Movie, UpsertMode::Reuse) => MOVIE_REUSE,
                (ReleaseKind::Comic, UpsertMode::Refresh) => COMIC_REFRESH,
                (ReleaseKind::Comic, UpsertMode::Reuse) => COMIC_REUSE,
            };
            if release.kind == ReleaseKind::Movie && release.imdb_id().is_none() {
                return Err(RepositoryError::Conflict(format!(
                    "movie '{}' has no imdb_id",
                    release.title
                )));
            }
            let sql = format!("{}{}", INSERT_COLUMNS, conflict);
            let row: UpsertReturnRow = bind_release(tx.query(AssertSqlSafe(sql)), release)
                .insert_returning_as()
                .await
                .map_err(db_err)?
                .ok_or_else(|| RepositoryError::Database("upsert returned no row".into()))?;
            let id = Id::from_uuid(row.id);
            if row.inserted {
                stats.created += 1;
            } else if mode == UpsertMode::Refresh {
                stats.updated += 1;
            } else {
                stats.reused += 1;
            }
            if let Some(character_id) = tag_character {
                let result = tx
                    .query(TAG_SQL)
                    .bind(id.as_uuid())
                    .bind(character_id.as_uuid())
                    .statement()
                    .await
                    .map_err(db_err)?;
                stats.tagged += result.rows_affected();
            }
            results.push((id, row.inserted));
        }
        tx.commit().await.map_err(db_err)?;

        let ids: Vec<Id> = results.iter().map(|(id, _)| *id).collect();
        let mut records = Self::find_by_ids(&ids).await?;
        let upserted = results
            .into_iter()
            .filter_map(|(id, created)| {
                records
                    .iter()
                    .position(|r| r.release.id == id)
                    .map(|pos| UpsertedRelease {
                        release: records.swap_remove(pos).release,
                        created,
                    })
            })
            .collect();
        Ok((upserted, stats))
    }

    async fn save_enrichment(
        &self,
        release: &Release,
        previous_date: Option<NaiveDate>,
    ) -> Result<(), RepositoryError> {
        let _ = previous_date;
        let movie = release.movie.clone().unwrap_or_default();
        Self::connection()?
            .query(
                r#"UPDATE releases SET
                    title = $2, release_date = $3, image_url = $4, description = $5,
                    runtime_minutes = $6, rated = $7, director = $8,
                    genres = ARRAY(SELECT jsonb_array_elements_text(($9::text)::jsonb)),
                    imdb_rating = $10::numeric, status = $11, sync_state = $12,
                    enriched_at = $13, updated_at = now()
                WHERE id = $1"#,
            )
            .bind(release.id.as_uuid())
            .bind(release.title.clone())
            .bind(to_civil_date(release.release_date))
            .bind(release.image_url.clone())
            .bind(release.description.clone())
            .bind(movie.runtime_minutes)
            .bind(movie.rated)
            .bind(movie.director)
            .bind(json_list(&movie.genres))
            .bind(movie.imdb_rating)
            .bind(release.status.as_str().to_string())
            .bind(release.sync_state.as_str().to_string())
            .bind(
                release
                    .enriched_at
                    .map(crate::persistence::models::from_chrono),
            )
            .statement()
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn mark_sync_state(&self, ids: &[Id], state: SyncState) -> Result<(), RepositoryError> {
        if ids.is_empty() {
            return Ok(());
        }
        let ids_json =
            serde_json::to_string(&ids.iter().map(|i| i.to_string()).collect::<Vec<_>>())
                .map_err(|e| RepositoryError::Serialization(e.to_string()))?;
        Self::connection()?
            .query(
                "UPDATE releases SET sync_state = $1, updated_at = now() \
                 WHERE id IN (SELECT jsonb_array_elements_text(($2::text)::jsonb)::uuid)",
            )
            .bind(state.as_str().to_string())
            .bind(ids_json)
            .statement()
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn tag_from_appearances(&self) -> Result<u64, RepositoryError> {
        let result = Self::connection()?
            .query(TAG_FROM_APPEARANCES_SQL)
            .statement()
            .await
            .map_err(db_err)?;
        Ok(result.rows_affected())
    }

    async fn tag_by_character_refs(
        &self,
        release_id: &Id,
        refs: &[String],
    ) -> Result<u64, RepositoryError> {
        if refs.is_empty() {
            return Ok(0);
        }
        let result = Self::connection()?
            .query(TAG_BY_REFS_SQL)
            .bind(release_id.as_uuid())
            .bind(json_list(refs))
            .statement()
            .await
            .map_err(db_err)?;
        Ok(result.rows_affected())
    }
}
