use std::sync::Arc;

use chrono::NaiveDate;
use laravel::Application;
use laravel::testing::prelude::*;

use marvel_api::bootstrap;
use marvel_application::{ReleaseFilter, ReleaseRepository, UpsertMode};
use marvel_core::Id;
use marvel_domain::{ComicDetails, Release, ReleaseKind};
use marvel_infrastructure::{AppConfig, Database, PostgresReleaseRepository};

const PASSWORD: &str = "Calendar-Test-Pass-1";

fn create() -> Application {
    let config_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config");
    let mut config = AppConfig::load("test", config_dir).expect("test config should load");
    if let Ok(url) = std::env::var("TEST_DATABASE_URL") {
        config.database.url = url;
    }
    bootstrap::application(config)
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .refresh_database()
        .create()
}

async fn token_for(app: &Application, admin: bool) -> String {
    let email = format!("calendar-{}@example.com", Id::new().as_str());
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
    let response = app
        .post("/api/v1/auth/login")
        .json(json!({ "email": email, "password": PASSWORD }))
        .await;
    response.assert_ok();
    response.json()["access_token"]
        .as_str()
        .expect("login returns an access token")
        .to_string()
}

async fn token(app: &Application) -> String {
    token_for(app, false).await
}

fn repo() -> PostgresReleaseRepository {
    PostgresReleaseRepository::new(Arc::new(Database {}))
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn titles(body: &serde_json::Value) -> Vec<String> {
    body["releases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["title"].as_str().unwrap().to_string())
        .collect()
}

fn filter(start: NaiveDate, end: NaiveDate) -> ReleaseFilter {
    ReleaseFilter {
        start,
        end,
        kind: None,
        include_variants: false,
        include_cancelled: false,
        query: None,
        character_id: None,
        limit: 2000,
    }
}

fn test_comic(external_id: &str, day: NaiveDate, variant: bool) -> Release {
    Release::new_comic(
        format!("Test Comic {}", external_id),
        day,
        "test",
        external_id.to_string(),
        ComicDetails {
            series: Some("Test Comic".into()),
            issue_number: Some("1".into()),
            is_variant: variant,
            creators: vec!["Test Writer".into()],
            price_cents: Some(499),
            foc_date: None,
        },
    )
}

#[laravel::test(app = create)]
async fn releases_require_a_bearer_token(app: Application) {
    app.get("/api/v1/releases?start=2026-12-13&end=2026-12-19")
        .await
        .assert_status(401);
    app.get("/api/v1/releases/summary?start=2026-12-13&end=2026-12-19")
        .await
        .assert_status(401);
}

#[laravel::test(app = create)]
async fn week_view_returns_seeded_movie_and_comics_in_date_order(app: Application) {
    let token = token(&app).await;
    let response = app
        .get("/api/v1/releases?start=2026-12-13&end=2026-12-19&kind=all")
        .token(&token)
        .await;
    response.assert_ok();
    let body = response.json();
    let titles = titles(&body);
    assert!(titles.contains(&"Avengers: Doomsday".to_string()));
    assert!(titles.contains(&"Spider-Man Demo Comic #8".to_string()));
    assert!(
        !titles.iter().any(|t| t.contains("Variant")),
        "variants are hidden by default"
    );
    let dates: Vec<&str> = body["releases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["release_date"].as_str().unwrap())
        .collect();
    let mut sorted = dates.clone();
    sorted.sort();
    assert_eq!(dates, sorted);
    assert_eq!(body["truncated"], json!(false));
    let doomsday = body["releases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == "Avengers: Doomsday")
        .unwrap();
    assert_eq!(doomsday["status"], "announced");
    assert_eq!(doomsday["date_may_change"], json!(true));
    assert_eq!(
        doomsday["imdb_url"],
        "https://www.imdb.com/title/tt21357150/"
    );
}

#[laravel::test(app = create)]
async fn variants_and_kind_filters_apply(app: Application) {
    let token = token(&app).await;
    let with_variants = app
        .get("/api/v1/releases?start=2026-12-13&end=2026-12-19&kind=comic&variants=true")
        .token(&token)
        .await
        .json();
    let titles_v = titles(&with_variants);
    assert!(titles_v.iter().any(|t| t.contains("Variant")));
    assert!(!titles_v.contains(&"Avengers: Doomsday".to_string()));

    let movies = app
        .get("/api/v1/releases?start=2026-01-01&end=2026-12-31&kind=movie")
        .token(&token)
        .await
        .json();
    assert_eq!(
        titles(&movies),
        vec!["Spider-Man: Brand New Day", "Avengers: Doomsday"]
    );
}

#[laravel::test(app = create)]
async fn bad_ranges_are_validation_errors(app: Application) {
    let token = token(&app).await;
    for path in [
        "/api/v1/releases?start=2026-12-19&end=2026-12-13",
        "/api/v1/releases?start=2026-01-01&end=2027-01-02",
        "/api/v1/releases?start=2026-13-01&end=2026-12-19",
        "/api/v1/releases?end=2026-12-19",
        "/api/v1/releases?start=2026-12-13&end=2026-12-19&kind=tv",
        "/api/v1/releases?start=2026-12-13&end=2026-12-19&variants=maybe",
        "/api/v1/releases/summary?start=2026-12-19&end=2026-12-13",
    ] {
        app.get(path)
            .token(&token)
            .await
            .assert_status(400)
            .assert_json_path("error.code", "VALIDATION_ERROR");
    }
}

#[laravel::test(app = create)]
async fn summary_counts_per_day(app: Application) {
    let token = token(&app).await;
    let response = app
        .get("/api/v1/releases/summary?start=2026-01-01&end=2026-12-31&kind=all")
        .token(&token)
        .await;
    response.assert_ok();
    let body = response.json();
    let days = body["days"].as_array().unwrap();
    let dec16 = days.iter().find(|d| d["date"] == "2026-12-16").unwrap();
    assert_eq!(dec16["comics"], json!(7));
    assert_eq!(dec16["movies"], json!(0));
    let dec18 = days.iter().find(|d| d["date"] == "2026-12-18").unwrap();
    assert_eq!(dec18["movies"], json!(1));
    let total: u64 = days
        .iter()
        .map(|d| d["comics"].as_u64().unwrap() + d["movies"].as_u64().unwrap())
        .sum();
    assert_eq!(body["total"], json!(total));
}

#[laravel::test(app = create)]
async fn release_detail_lists_tagged_seed_characters(app: Application) {
    let token = token(&app).await;
    let list = app
        .get("/api/v1/releases?start=2012-05-04&end=2012-05-04&kind=movie")
        .token(&token)
        .await
        .json();
    let avengers = &list["releases"][0];
    assert_eq!(avengers["title"], "The Avengers");
    let id = avengers["id"].as_str().unwrap();
    let detail = app
        .get(&format!("/api/v1/releases/{}", id))
        .token(&token)
        .await;
    detail.assert_ok();
    let aliases: Vec<String> = detail.json()["characters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["alias"].as_str().unwrap().to_string())
        .collect();
    for alias in ["Captain America", "Iron Man", "Loki", "Thor"] {
        assert!(aliases.contains(&alias.to_string()), "missing {alias}");
    }

    let iron_man_id = detail.json()["characters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["alias"] == "Iron Man")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let films = app
        .get(&format!(
            "/api/v1/characters/{}/releases?kind=movie",
            iron_man_id
        ))
        .token(&token)
        .await
        .json();
    let film_titles = titles(&films);
    assert!(film_titles.contains(&"Iron Man".to_string()));
    assert!(film_titles.contains(&"Avengers: Endgame".to_string()));

    app.get(&format!("/api/v1/releases/{}", Id::new()))
        .token(&token)
        .await
        .assert_status(404);
}

#[laravel::test(app = create)]
async fn repository_upsert_is_idempotent(_app: Application) {
    let repo = repo();
    let day = date(2030, 1, 9);
    let comic = test_comic("repo-1", day, false);

    let (first, stats) = repo
        .upsert(&[comic.clone()], UpsertMode::Refresh, None)
        .await
        .unwrap();
    assert_eq!(stats.created, 1);
    assert!(first[0].created);

    let mut renamed = comic.clone();
    renamed.title = "Test Comic repo-1 (renamed)".into();
    let (second, stats) = repo
        .upsert(&[renamed], UpsertMode::Refresh, None)
        .await
        .unwrap();
    assert_eq!((stats.created, stats.updated), (0, 1));
    assert_eq!(second[0].release.id, first[0].release.id);
    assert_eq!(second[0].release.title, "Test Comic repo-1 (renamed)");

    let rows = repo.list(&filter(day, day)).await.unwrap();
    assert_eq!(rows.len(), 1);
}

#[laravel::test(app = create)]
async fn repository_reuse_mode_tags_once(_app: Application) {
    let repo = repo();
    let day = date(2030, 2, 6);
    let movie = Release::new_movie("Test Movie".into(), day, "tt0000001".into(), "seed");
    let character_id: uuid::Uuid = laravel::db::connection("default")
        .unwrap()
        .query("SELECT id FROM characters WHERE alias = 'Thor' LIMIT 1")
        .scalar()
        .await
        .unwrap()
        .unwrap();
    let character = Id::from_uuid(character_id);

    let (_, first) = repo
        .upsert(&[movie.clone()], UpsertMode::Reuse, Some(character))
        .await
        .unwrap();
    assert_eq!((first.created, first.tagged), (1, 1));
    let (_, again) = repo
        .upsert(&[movie], UpsertMode::Reuse, Some(character))
        .await
        .unwrap();
    assert_eq!((again.created, again.reused, again.tagged), (0, 1, 0));

    let mut f = filter(day, day);
    f.character_id = Some(character);
    let rows = repo.list(&f).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].characters.len(), 1);
    assert_eq!(rows[0].release.kind, ReleaseKind::Movie);
}

#[laravel::test(app = create)]
async fn repository_variant_filter_and_search(_app: Application) {
    let repo = repo();
    let day = date(2030, 3, 6);
    repo.upsert(
        &[
            test_comic("search-a", day, false),
            test_comic("search-a-variant", day, true),
        ],
        UpsertMode::Refresh,
        None,
    )
    .await
    .unwrap();

    assert_eq!(repo.list(&filter(day, day)).await.unwrap().len(), 1);
    let mut with_variants = filter(day, day);
    with_variants.include_variants = true;
    assert_eq!(repo.list(&with_variants).await.unwrap().len(), 2);

    let mut search = with_variants.clone();
    search.query = Some("variant".into());
    let found = repo.list(&search).await.unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].release.is_variant());

    let mut wildcard = with_variants;
    wildcard.query = Some("%".into());
    assert!(repo.list(&wildcard).await.unwrap().is_empty());

    let summary = repo.summary(&filter(day, day)).await.unwrap();
    assert_eq!(summary.len(), 1);
    assert_eq!(summary[0].comics, 1);
}
