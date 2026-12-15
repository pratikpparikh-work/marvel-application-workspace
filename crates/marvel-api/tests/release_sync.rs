use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::NaiveDate;
use laravel::Application;
use laravel::testing::prelude::*;

use marvel_api::bootstrap;
use marvel_api::state::build_release_sync;
use marvel_application::{
    EnrichOptions, MetadataError, MovieCandidate, MovieMetadata, MovieMetadataClient,
    ReleaseFilter, ReleaseRepository, SyncOutcome,
};
use marvel_core::Id;
use marvel_domain::{Alias, Alignment, Character, RealName, ReleaseKind, Status, SyncState};
use marvel_infrastructure::{AppConfig, Database, PostgresReleaseRepository};

const PASSWORD: &str = "Calendar-Test-Pass-1";

fn config() -> AppConfig {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config");
    let mut config = AppConfig::load("test", config_dir).expect("test config should load");
    if let Ok(url) = std::env::var("TEST_DATABASE_URL") {
        config.database.url = url;
    }
    config
}

fn create() -> Application {
    bootstrap::application(config())
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .refresh_database()
        .create()
}

#[derive(Default)]
struct FakeOmdb {
    calls: Mutex<HashMap<String, u32>>,
    fail_with: Mutex<Option<MetadataError>>,
    titles: Mutex<HashMap<String, String>>,
}

impl FakeOmdb {
    fn total_calls(&self) -> u32 {
        self.calls.lock().unwrap().values().sum()
    }

    fn calls_for(&self, imdb_id: &str) -> u32 {
        *self.calls.lock().unwrap().get(imdb_id).unwrap_or(&0)
    }
}

#[async_trait]
impl MovieMetadataClient for FakeOmdb {
    async fn fetch_by_imdb_id(&self, imdb_id: &str) -> Result<MovieMetadata, MetadataError> {
        *self
            .calls
            .lock()
            .unwrap()
            .entry(imdb_id.to_string())
            .or_default() += 1;
        if let Some(err) = self.fail_with.lock().unwrap().clone() {
            return Err(err);
        }
        let title = self
            .titles
            .lock()
            .unwrap()
            .get(imdb_id)
            .cloned()
            .unwrap_or_default();
        Ok(MovieMetadata {
            imdb_id: imdb_id.to_string(),
            title,
            released: None,
            runtime_minutes: Some(120),
            rated: Some("PG-13".into()),
            director: Some("Test Director".into()),
            genres: vec!["Action".into()],
            plot: Some("Test plot".into()),
            poster_url: Some(format!("https://img.example.com/{}.jpg", imdb_id)),
            imdb_rating: Some(7.5),
        })
    }

    async fn search(
        &self,
        _query: &str,
        _year: Option<i32>,
    ) -> Result<Vec<MovieCandidate>, MetadataError> {
        Ok(vec![])
    }
}

async fn fake_with_titles() -> Arc<FakeOmdb> {
    let fake = Arc::new(FakeOmdb::default());
    let rows: Vec<(String, String)> = laravel::db::connection("default")
        .unwrap()
        .query("SELECT imdb_id, title FROM releases WHERE kind = 'movie'")
        .select()
        .await
        .unwrap()
        .into_iter()
        .map(|r| (r.try_get(0).unwrap(), r.try_get(1).unwrap()))
        .collect();
    fake.titles.lock().unwrap().extend(rows);
    fake
}

fn repo() -> Arc<dyn ReleaseRepository> {
    Arc::new(PostgresReleaseRepository::new(Arc::new(Database {})))
}

async fn insert_character(alias: &str, external_id: &str) -> Character {
    let character = Character::new(
        Alias::new(alias).unwrap(),
        RealName::new("Test Person").unwrap(),
        None,
        Alignment::Hero,
        Status::Active,
        None,
    )
    .with_media(None, Some(external_id.to_string()));
    laravel::db::connection("default")
        .unwrap()
        .query(
            "INSERT INTO characters (id, alias, real_name, alignment, status, external_id, created_at, updated_at) \
             VALUES ($1, $2, 'Test Person', 'hero', 'active', $3, now(), now())",
        )
        .bind(character.id.as_uuid())
        .bind(alias.to_string())
        .bind(external_id.to_string())
        .statement()
        .await
        .unwrap();
    character
}

async fn scalar_i64(sql: &'static str, imdb_id: &str) -> i64 {
    laravel::db::connection("default")
        .unwrap()
        .query(sql)
        .bind(imdb_id.to_string())
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test(app = create)]
async fn shared_film_is_one_release_with_two_tags_and_one_omdb_call(_app: Application) {
    let fake = fake_with_titles().await;
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let iron_man = insert_character("Iron Man (test)", "346").await;
    let captain = insert_character("Captain America (test)", "149").await;

    let first = service.sync_for_character(&iron_man).await;
    assert!(!first.failed, "{:?}", first.message);
    assert!(first.tagged >= 8, "Iron Man is in at least 8 films");
    let calls_after_first = fake.total_calls();
    assert_eq!(calls_after_first as u64, first.omdb_calls);

    let second = service.sync_for_character(&captain).await;
    assert!(!second.failed, "{:?}", second.message);
    assert!(second.tagged >= 5);

    let endgame = "tt4154796";
    assert_eq!(fake.calls_for(endgame), 1, "shared film fetched once");
    assert_eq!(fake.calls_for("tt0848228"), 1, "The Avengers fetched once");
    assert_eq!(
        scalar_i64(
            "SELECT count(*)::int8 FROM releases WHERE imdb_id = $1",
            endgame
        )
        .await,
        1
    );
    let tags = scalar_i64(
        "SELECT count(*)::int8 FROM release_characters rc JOIN releases r ON r.id = rc.release_id \
         JOIN characters c ON c.id = rc.character_id \
         WHERE r.imdb_id = $1 AND c.external_id IN ('346', '149')",
        endgame,
    )
    .await;
    assert_eq!(tags, 2);

    let calls_before = fake.total_calls();
    let again = service.sync_for_character(&iron_man).await;
    assert_eq!(again.tagged, 0, "re-sync adds no tags");
    assert_eq!(again.created, 0);
    assert_eq!(
        fake.total_calls(),
        calls_before,
        "fresh films are not refetched"
    );

    let enriched = repo()
        .find_by_imdb_ids(&[endgame.to_string()])
        .await
        .unwrap();
    let movie = enriched[0].movie.clone().unwrap();
    assert_eq!(movie.runtime_minutes, Some(120));
    assert!(enriched[0].enriched_at.is_some());
}

#[laravel::test(app = create)]
async fn character_sync_survives_metadata_failure(_app: Application) {
    let fake = Arc::new(FakeOmdb::default());
    *fake.fail_with.lock().unwrap() = Some(MetadataError::Transient("timeout".into()));
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let spidey = insert_character("Spider-Man (test)", "620").await;
    let summary = service.sync_for_character(&spidey).await;
    assert!(!summary.failed);
    assert!(summary.tagged >= 4, "films are still tagged from seed data");
    assert!(summary.message.unwrap().contains("timeout"));
}

#[laravel::test(app = create)]
async fn enrichment_without_key_keeps_seed_data(_app: Application) {
    let service = build_release_sync(&config(), repo(), None);
    let report = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(report.outcome, SyncOutcome::Skipped);
    assert_eq!(report.omdb_calls, 0);
    assert!(report.total >= 40);
    let rows = repo()
        .list(&ReleaseFilter {
            start: NaiveDate::from_ymd_opt(2008, 1, 1).unwrap(),
            end: NaiveDate::from_ymd_opt(2008, 12, 31).unwrap(),
            kind: Some(ReleaseKind::Movie),
            include_variants: false,
            include_cancelled: false,
            query: None,
            character_id: None,
            limit: 100,
        })
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
}

#[laravel::test(app = create)]
async fn invalid_key_fails_fast_and_leaves_rest_pending(_app: Application) {
    let fake = Arc::new(FakeOmdb::default());
    *fake.fail_with.lock().unwrap() = Some(MetadataError::InvalidKey);
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let report = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(fake.total_calls(), 1, "no retry loop on a rejected key");
    assert_eq!(report.outcome, SyncOutcome::Failed);
    assert_eq!(report.pending, report.total);
    assert!(
        report
            .messages
            .iter()
            .any(|m| m.contains("OMDb key rejected"))
    );
    let pending = scalar_i64(
        "SELECT count(*)::int8 FROM releases WHERE kind = 'movie' AND sync_state = $1",
        SyncState::Pending.as_str(),
    )
    .await;
    assert_eq!(pending as u64, report.total);
}

#[laravel::test(app = create)]
async fn pending_movies_recover_on_the_next_run_after_a_bad_key(_app: Application) {
    let fake = Arc::new(FakeOmdb::default());
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    *fake.fail_with.lock().unwrap() = Some(MetadataError::InvalidKey);
    let failed = service
        .enrich_movies(&EnrichOptions {
            force: true,
            ..EnrichOptions::default()
        })
        .await
        .unwrap();
    assert_eq!(failed.pending, failed.total);
    *fake.fail_with.lock().unwrap() = None;
    let recovered = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(
        recovered.enriched, recovered.total,
        "{:?}",
        recovered.messages
    );
    let pending = scalar_i64(
        "SELECT count(*)::int8 FROM releases WHERE kind = 'movie' AND sync_state = $1",
        SyncState::Pending.as_str(),
    )
    .await;
    assert_eq!(pending, 0);
}

#[laravel::test(app = create)]
async fn rate_limit_stops_the_run(_app: Application) {
    let fake = Arc::new(FakeOmdb::default());
    *fake.fail_with.lock().unwrap() = Some(MetadataError::RateLimited);
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let report = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(fake.total_calls(), 1);
    assert_eq!(report.pending, report.total);
}

#[laravel::test(app = create)]
async fn mismatched_title_is_flagged_not_overwritten(_app: Application) {
    let fake = Arc::new(FakeOmdb::default());
    fake.titles
        .lock()
        .unwrap()
        .insert("tt0371746".into(), "A Completely Different Film".into());
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let report = service
        .enrich_movies(&EnrichOptions {
            imdb_id: Some("tt0371746".into()),
            force: true,
            delay_seconds: 0,
        })
        .await
        .unwrap();
    assert_eq!(report.total, 1);
    assert_eq!(report.needs_review, 1);
    let movie = repo()
        .find_by_imdb_ids(&["tt0371746".to_string()])
        .await
        .unwrap()
        .remove(0);
    assert_eq!(movie.title, "Iron Man");
    assert_eq!(movie.sync_state, SyncState::NeedsReview);
}

#[laravel::test(app = create)]
async fn movie_sync_route_requires_admin_and_skips_without_key(app: Application) {
    let mut tokens = Vec::new();
    for admin in [false, true] {
        let email = format!("sync-{}@example.com", Id::new().as_str());
        app.post("/api/v1/auth/register")
            .json(json!({ "email": email, "password": PASSWORD }))
            .await
            .assert_status(201);
        if admin {
            laravel::db::connection("default")
                .unwrap()
                .query("UPDATE users SET role = 'admin' WHERE email = $1")
                .bind(email.clone())
                .statement()
                .await
                .unwrap();
        }
        let login = app
            .post("/api/v1/auth/login")
            .json(json!({ "email": email, "password": PASSWORD }))
            .await;
        tokens.push(login.json()["access_token"].as_str().unwrap().to_string());
    }
    app.post("/api/v1/sync/releases/movies")
        .token(&tokens[0])
        .await
        .assert_status(403);
    let response = app
        .post("/api/v1/sync/releases/movies")
        .token(&tokens[1])
        .await;
    response.assert_ok();
    assert_eq!(response.json()["outcome"], "skipped");
    app.get("/api/v1/sync/releases/discover?year=2027")
        .token(&tokens[1])
        .await
        .assert_status(400);
}

#[laravel::test(app = create)]
async fn comic_import_is_idempotent_and_tags_characters(_app: Application) {
    let service = build_release_sync(&config(), repo(), None);
    let spidey = insert_character("Spider-Man (comic test)", "620").await;
    let start = NaiveDate::from_ymd_opt(2026, 12, 1);
    let end = NaiveDate::from_ymd_opt(2027, 1, 31);

    let first = service.sync_comics(start, end).await.unwrap();
    assert_eq!(first.outcome, SyncOutcome::Success, "{:?}", first.messages);
    assert_eq!(first.failed, 0);
    assert_eq!(first.total, 15);
    assert_eq!(first.created + first.updated, 15);
    let spidey_tags = laravel::db::connection("default")
        .unwrap()
        .query("SELECT count(*)::int8 FROM release_characters rc JOIN releases r ON r.id = rc.release_id WHERE rc.character_id = $1 AND r.kind = 'comic'")
        .bind(spidey.id.as_uuid())
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    assert!(
        spidey_tags >= 2,
        "spider-man demo comics tagged: {spidey_tags}"
    );

    let second = service.sync_comics(start, end).await.unwrap();
    assert_eq!(second.created, 0);
    assert_eq!(second.tagged, 0);
    let rows = scalar_i64(
        "SELECT count(*)::int8 FROM releases WHERE kind = 'comic' AND source = $1",
        "file",
    )
    .await;
    assert_eq!(rows, 15);
}

#[laravel::test(app = create)]
async fn comic_sync_rejects_bad_windows(_app: Application) {
    let service = build_release_sync(&config(), repo(), None);
    let a = NaiveDate::from_ymd_opt(2026, 12, 31);
    let b = NaiveDate::from_ymd_opt(2026, 12, 1);
    assert!(service.sync_comics(a, b).await.is_err());
    let far = NaiveDate::from_ymd_opt(2030, 1, 1);
    assert!(service.sync_comics(b, far).await.is_err());
}

#[laravel::test(app = create)]
async fn appearances_are_backfilled_as_release_tags(_app: Application) {
    let character = insert_character("Backfill Hero", "999999").await;
    laravel::db::connection("default")
        .unwrap()
        .query("INSERT INTO appearances (character_id, title, media_type, release_date) VALUES ($1, 'eternals', 'film', '2021-11-05')")
        .bind(character.id.as_uuid())
        .statement()
        .await
        .unwrap();
    let service = build_release_sync(&config(), repo(), None);
    assert!(service.backfill_from_appearances().await.unwrap() >= 1);
    let tagged = laravel::db::connection("default")
        .unwrap()
        .query("SELECT count(*)::int8 FROM release_characters rc JOIN releases r ON r.id = rc.release_id WHERE rc.character_id = $1 AND r.title = 'Eternals'")
        .bind(character.id.as_uuid())
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tagged, 1);
    assert_eq!(service.backfill_from_appearances().await.unwrap(), 0);
}

#[laravel::test(app = create)]
async fn comic_sync_route_is_admin_only_and_validates_dates(app: Application) {
    let email = format!("comics-{}@example.com", Id::new().as_str());
    app.post("/api/v1/auth/register")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await
        .assert_status(201);
    let login = app
        .post("/api/v1/auth/login")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await;
    let user_token = login.json()["access_token"].as_str().unwrap().to_string();
    app.post("/api/v1/sync/releases/comics")
        .token(&user_token)
        .await
        .assert_status(403);
    laravel::db::connection("default")
        .unwrap()
        .query("UPDATE users SET role = 'admin' WHERE email = $1")
        .bind(email.clone())
        .statement()
        .await
        .unwrap();
    let login = app
        .post("/api/v1/auth/login")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await;
    let admin_token = login.json()["access_token"].as_str().unwrap().to_string();
    app.post("/api/v1/sync/releases/comics?start=12/01/2026")
        .token(&admin_token)
        .await
        .assert_status(400);
    let ok = app
        .post("/api/v1/sync/releases/comics?start=2026-12-01&end=2027-01-31")
        .token(&admin_token)
        .await;
    ok.assert_ok();
    assert_eq!(ok.json()["kind"], "comics");
    assert_eq!(ok.json()["total"], 15);
}
