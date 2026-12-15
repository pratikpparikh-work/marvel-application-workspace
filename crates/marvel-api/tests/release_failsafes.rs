use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use chrono::NaiveDate;
use laravel::Application;
use laravel::testing::prelude::*;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

use marvel_api::bootstrap;
use marvel_api::state::{build_omdb_client, build_release_sync};
use marvel_application::{
    EnrichOptions, MetadataError, MovieCandidate, MovieMetadata, MovieMetadataClient,
    ReleaseRepository, SyncOutcome,
};
use marvel_core::Id;
use marvel_infrastructure::{AppConfig, Database, PostgresReleaseRepository};

const PASSWORD: &str = "Calendar-Test-Pass-1";
const DOOMSDAY: &str = "tt21357150";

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

fn create_disabled() -> Application {
    let mut config = config();
    config.releases.enabled = false;
    bootstrap::application(config)
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .refresh_database()
        .create()
}

fn repo() -> Arc<dyn ReleaseRepository> {
    Arc::new(PostgresReleaseRepository::new(Arc::new(Database {})))
}

fn omdb_config(server: &MockServer) -> AppConfig {
    let mut config = config();
    config.external.omdb_api_key = "fake-test-key".into();
    config.external.omdb_base_url = format!("{}/", server.uri());
    config.releases.max_retries = 0;
    config.releases.request_timeout_seconds = 2;
    config
}

fn omdb_movie(title: &str) -> serde_json::Value {
    serde_json::json!({
        "Title": title, "Released": "N/A", "Runtime": "120 min", "Response": "True",
        "imdbID": "tt0000000", "Type": "movie"
    })
}

async fn count(sql: &'static str) -> i64 {
    laravel::db::connection("default")
        .unwrap()
        .query(sql)
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test(app = create)]
async fn circuit_breaker_opens_after_consecutive_failures(_app: Application) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let config = omdb_config(&server);
    let service = build_release_sync(&config, repo(), build_omdb_client(&config));
    let report = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(report.omdb_calls, 5, "{:?}", report.messages);
    assert_eq!(server.received_requests().await.unwrap().len(), 5);
    assert_eq!(report.pending, report.total);
    assert_eq!(
        report.outcome,
        SyncOutcome::Partial,
        "catalog refreshed, enrichment pending"
    );
    assert_eq!(report.outcome.exit_code(), 2);
    assert!(
        report
            .messages
            .iter()
            .any(|m| m.contains("circuit breaker"))
    );
    assert!(report.messages.iter().all(|m| !m.contains("fake-test-key")));
    assert_eq!(
        count("SELECT count(*)::int8 FROM releases WHERE kind = 'movie'").await,
        40,
        "nothing deleted"
    );
}

#[laravel::test(app = create)]
async fn daily_budget_caps_omdb_calls_across_runs(_app: Application) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(omdb_movie("Whatever")))
        .mount(&server)
        .await;
    let mut config = omdb_config(&server);
    config.releases.omdb_daily_budget = 3;
    let service = build_release_sync(&config, repo(), build_omdb_client(&config));
    let first = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(first.omdb_calls, 3);
    assert_eq!(first.pending, first.total - 3);
    assert_eq!(first.outcome, SyncOutcome::Partial);
    assert!(first.messages.iter().any(|m| m.contains("daily budget")));

    let second = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(second.omdb_calls, 0, "budget already spent today");
    let status = service.status().await.unwrap();
    assert_eq!(status.omdb_calls_today, 3);
    assert_eq!(status.omdb_daily_budget, 3);
}

#[laravel::test(app = create)]
async fn second_sync_of_the_same_kind_exits_as_already_running(_app: Application) {
    let r = repo();
    let held = r
        .begin_sync_run("movies", chrono::Duration::hours(2))
        .await
        .unwrap();
    assert!(held.is_some());
    let service = build_release_sync(&config(), r.clone(), None);
    let report = service
        .enrich_movies(&EnrichOptions::default())
        .await
        .unwrap();
    assert_eq!(report.outcome, SyncOutcome::AlreadyRunning);
    assert_eq!(report.outcome.exit_code(), 0);
    assert!(report.messages[0].contains("already running"));

    let comics = service.sync_comics(None, None).await.unwrap();
    assert_ne!(
        comics.outcome,
        SyncOutcome::AlreadyRunning,
        "locks are per kind"
    );

    let taken_over = r
        .begin_sync_run("movies", chrono::Duration::zero())
        .await
        .unwrap();
    assert!(
        taken_over.is_some(),
        "a stuck run is abandoned after the timeout"
    );
    assert_eq!(
        count("SELECT count(*)::int8 FROM release_sync_runs WHERE status = 'abandoned'").await,
        1
    );
}

#[derive(Default)]
struct SlowOmdb {
    calls: Mutex<u32>,
    released: HashMap<String, NaiveDate>,
}

#[async_trait]
impl MovieMetadataClient for SlowOmdb {
    async fn fetch_by_imdb_id(&self, imdb_id: &str) -> Result<MovieMetadata, MetadataError> {
        *self.calls.lock().unwrap() += 1;
        tokio::time::sleep(Duration::from_millis(150)).await;
        Ok(MovieMetadata {
            imdb_id: imdb_id.to_string(),
            title: String::new(),
            released: self.released.get(imdb_id).copied(),
            runtime_minutes: None,
            rated: None,
            director: None,
            genres: vec![],
            plot: None,
            poster_url: None,
            imdb_rating: None,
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

#[laravel::test(app = create)]
async fn two_syncs_at_once_run_only_one(_app: Application) {
    let fake = Arc::new(SlowOmdb::default());
    let service = build_release_sync(&config(), repo(), Some(fake.clone()));
    let options = EnrichOptions {
        imdb_id: Some(DOOMSDAY.into()),
        force: true,
        delay_seconds: 0,
    };
    let (a, b) = tokio::join!(
        service.enrich_movies(&options),
        service.enrich_movies(&options)
    );
    let outcomes = [a.unwrap().outcome, b.unwrap().outcome];
    assert_eq!(
        outcomes
            .iter()
            .filter(|o| **o == SyncOutcome::AlreadyRunning)
            .count(),
        1,
        "{outcomes:?}"
    );
    assert_eq!(*fake.calls.lock().unwrap(), 1);
}

#[laravel::test(app = create)]
async fn moved_release_dates_are_recorded_and_shown(app: Application) {
    let new_date = NaiveDate::from_ymd_opt(2027, 5, 7).unwrap();
    let fake = Arc::new(SlowOmdb {
        released: HashMap::from([(DOOMSDAY.to_string(), new_date)]),
        ..Default::default()
    });
    let service = build_release_sync(&config(), repo(), Some(fake));
    service
        .enrich_movies(&EnrichOptions {
            imdb_id: Some(DOOMSDAY.into()),
            force: true,
            delay_seconds: 0,
        })
        .await
        .unwrap();
    let release = repo()
        .find_by_imdb_ids(&[DOOMSDAY.to_string()])
        .await
        .unwrap()
        .remove(0);
    assert_eq!(release.release_date, new_date);
    let record = repo().find_by_id(&release.id).await.unwrap().unwrap();
    assert_eq!(record.previous_date, NaiveDate::from_ymd_opt(2026, 12, 18));

    let token = token_for(&app, false).await;
    let detail = app
        .get(&format!("/api/v1/releases/{}", release.id))
        .token(&token)
        .await;
    detail.assert_ok();
    assert_eq!(detail.json()["previous_date"], "2026-12-18");
}

#[laravel::test(app = create)]
async fn missing_comics_are_flagged_stale_never_deleted(_app: Application) {
    laravel::db::connection("default")
        .unwrap()
        .query(
            "INSERT INTO releases (kind, title, release_date, source, external_id, last_seen_at) \
             VALUES ('comic', 'Gone From Source #1', '2026-12-16', 'file', 'gone-1', now() - interval '40 days')",
        )
        .statement()
        .await
        .unwrap();
    let service = build_release_sync(&config(), repo(), None);
    let report = service
        .sync_comics(
            NaiveDate::from_ymd_opt(2026, 12, 1),
            NaiveDate::from_ymd_opt(2027, 1, 31),
        )
        .await
        .unwrap();
    assert!(
        report.messages.iter().any(|m| m.contains("flagged stale")),
        "{:?}",
        report.messages
    );
    assert_eq!(
        count("SELECT count(*)::int8 FROM releases WHERE external_id = 'gone-1' AND sync_state = 'stale'").await,
        1
    );
    assert_eq!(
        count("SELECT count(*)::int8 FROM releases WHERE sync_state = 'stale' AND external_id <> 'gone-1'").await,
        0,
        "rows still in the file stay fresh"
    );
}

#[laravel::test(app = create)]
async fn empty_source_for_a_stored_window_deletes_nothing(_app: Application) {
    let dir = std::env::temp_dir().join(format!("empty-comics-{}", Id::new().as_str()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("empty.json"), r#"{"comics": []}"#).unwrap();
    let mut config = config();
    config.releases.comics_dir = dir.to_string_lossy().to_string();
    let service = build_release_sync(&config, repo(), None);
    let before = count("SELECT count(*)::int8 FROM releases WHERE kind = 'comic'").await;
    let report = service
        .sync_comics(
            NaiveDate::from_ymd_opt(2026, 12, 1),
            NaiveDate::from_ymd_opt(2027, 1, 31),
        )
        .await
        .unwrap();
    assert!(
        report
            .messages
            .iter()
            .any(|m| m.contains("Nothing was deleted"))
    );
    assert_eq!(
        count("SELECT count(*)::int8 FROM releases WHERE kind = 'comic'").await,
        before
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[laravel::test(app = create)]
async fn same_comic_from_another_source_is_not_imported_twice(_app: Application) {
    laravel::db::connection("default")
        .unwrap()
        .query("DELETE FROM releases WHERE source = 'file' AND external_id = 'demo-spider-man-7'")
        .statement()
        .await
        .unwrap();
    laravel::db::connection("default")
        .unwrap()
        .query(
            "INSERT INTO releases (kind, title, release_date, source, external_id, series, issue_number, is_variant) \
             VALUES ('comic', 'Spider-Man Demo Comic #7', '2026-12-09', 'metron', 'm-1', 'Spider-Man Demo Comic', '7', false)",
        )
        .statement()
        .await
        .unwrap();
    let service = build_release_sync(&config(), repo(), None);
    let report = service
        .sync_comics(
            NaiveDate::from_ymd_opt(2026, 12, 1),
            NaiveDate::from_ymd_opt(2027, 1, 31),
        )
        .await
        .unwrap();
    assert_eq!(report.needs_review, 1, "{:?}", report.messages);
    assert!(
        report
            .messages
            .iter()
            .any(|m| m.contains("likely duplicate"))
    );
    assert_eq!(
        count("SELECT count(*)::int8 FROM releases WHERE series = 'Spider-Man Demo Comic' AND issue_number = '7'").await,
        1
    );
}

async fn token_for(app: &Application, admin: bool) -> String {
    let email = format!("failsafe-{}@example.com", Id::new().as_str());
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
    login.json()["access_token"].as_str().unwrap().to_string()
}

#[laravel::test(app = create)]
async fn status_route_and_health_show_the_last_successful_sync(app: Application) {
    let token = token_for(&app, true).await;
    app.post("/api/v1/sync/releases/comics?start=2026-12-01&end=2027-01-31")
        .token(&token)
        .await
        .assert_ok();
    let status = app.get("/api/v1/sync/releases/status").token(&token).await;
    status.assert_ok();
    let body = status.json();
    assert!(body["last_success"]["comics"].is_string(), "{body}");
    assert_eq!(body["recent_runs"][0]["kind"], "comics");
    assert_eq!(body["recent_runs"][0]["total"], 15);
    assert_eq!(body["omdb_configured"], false);

    let health = app.get("/api/v1/health").await;
    health.assert_ok();
    assert_eq!(health.json()["releases"]["enabled"], true);
    assert!(health.json()["releases"]["last_success"]["comics"].is_string());
}

#[laravel::test(app = create_disabled)]
async fn kill_switch_hides_release_routes(app: Application) {
    let token = token_for(&app, true).await;
    app.get("/api/v1/releases?start=2026-12-13&end=2026-12-19")
        .token(&token)
        .await
        .assert_status(404);
    app.get("/api/v1/releases/summary?start=2026-12-01&end=2026-12-31")
        .token(&token)
        .await
        .assert_status(404);
    app.post("/api/v1/sync/releases/movies")
        .token(&token)
        .await
        .assert_status(404);
    let health = app.get("/api/v1/health").await;
    health.assert_ok();
    assert_eq!(health.json()["releases"]["enabled"], false);
    app.get("/api/v1/characters")
        .token(&token)
        .await
        .assert_ok();
}
