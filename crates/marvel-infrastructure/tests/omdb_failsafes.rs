use std::time::Duration;

use marvel_application::{MetadataError, MovieMetadataClient};
use marvel_infrastructure::{OmdbClient, OmdbSettings};
use serde_json::json;
use wiremock::matchers::{method, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const KEY: &str = "test-secret-key-7f3a";

fn client(server: &MockServer, retries: u32, timeout_ms: u64) -> OmdbClient {
    OmdbClient::new(OmdbSettings {
        base_url: format!("{}/", server.uri()),
        api_key: KEY.to_string(),
        timeout: Duration::from_millis(timeout_ms),
        max_retries: retries,
        backoff_base: Duration::from_millis(5),
    })
}

fn movie() -> serde_json::Value {
    json!({
        "Title": "Avengers: Endgame", "Year": "2019", "Rated": "PG-13",
        "Released": "26 Apr 2019", "Runtime": "181 min", "Genre": "Action, Adventure",
        "Director": "Anthony Russo, Joe Russo", "Plot": "After Thanos...",
        "Poster": "https://example.com/p.jpg", "imdbRating": "8.4",
        "imdbID": "tt4154796", "Type": "movie", "Response": "True"
    })
}

fn assert_no_key(err: &MetadataError) {
    assert!(!err.to_string().contains(KEY), "key leaked: {err}");
    assert!(!format!("{err:?}").contains(KEY), "key leaked: {err:?}");
}

async fn hits(server: &MockServer) -> usize {
    server.received_requests().await.unwrap_or_default().len()
}

#[tokio::test]
async fn retries_server_errors_then_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(query_param("i", "tt4154796"))
        .and(query_param("apikey", KEY))
        .respond_with(ResponseTemplate::new(200).set_body_json(movie()))
        .mount(&server)
        .await;
    let meta = client(&server, 3, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap();
    assert_eq!(meta.runtime_minutes, Some(181));
    assert_eq!(hits(&server).await, 3);
}

#[tokio::test]
async fn persistent_server_errors_stop_after_max_retries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let err = client(&server, 2, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert!(matches!(err, MetadataError::Transient(_)), "{err:?}");
    assert!(!err.stops_run());
    assert_eq!(hits(&server).await, 3);
    assert_no_key(&err);
}

#[tokio::test]
async fn client_errors_are_never_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_string("not here"))
        .mount(&server)
        .await;
    let err = client(&server, 3, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert_eq!(hits(&server).await, 1);
    assert_no_key(&err);
}

#[tokio::test]
async fn request_limit_stops_without_retry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"Response": "False", "Error": "Request limit reached!"})),
        )
        .mount(&server)
        .await;
    let err = client(&server, 3, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert!(matches!(err, MetadataError::RateLimited), "{err:?}");
    assert!(err.stops_run());
    assert_eq!(hits(&server).await, 1);
}

#[tokio::test]
async fn invalid_key_fails_fast_with_clear_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"Response": "False", "Error": "Invalid API key!"})),
        )
        .mount(&server)
        .await;
    let err = client(&server, 3, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert!(matches!(err, MetadataError::InvalidKey), "{err:?}");
    assert!(err.to_string().contains("MARVEL_EXTERNAL__OMDB_API_KEY"));
    assert_eq!(hits(&server).await, 1);
    assert_no_key(&err);
}

#[tokio::test]
async fn malformed_json_is_invalid_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"Title\": \"Broken"))
        .mount(&server)
        .await;
    let err = client(&server, 3, 2000)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert!(matches!(err, MetadataError::Invalid(_)), "{err:?}");
    assert_eq!(hits(&server).await, 1);
    assert_no_key(&err);
}

#[tokio::test]
async fn timeouts_retry_then_fail_without_leaking_the_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(movie())
                .set_delay(Duration::from_millis(800)),
        )
        .mount(&server)
        .await;
    let err = client(&server, 1, 150)
        .fetch_by_imdb_id("tt4154796")
        .await
        .unwrap_err();
    assert!(matches!(err, MetadataError::Transient(_)), "{err:?}");
    assert_eq!(hits(&server).await, 2);
    assert_no_key(&err);
}

#[tokio::test]
async fn unreachable_host_error_hides_the_key() {
    let client = OmdbClient::new(OmdbSettings {
        base_url: "http://127.0.0.1:9/".to_string(),
        api_key: KEY.to_string(),
        timeout: Duration::from_millis(300),
        max_retries: 0,
        backoff_base: Duration::from_millis(1),
    });
    let err = client.fetch_by_imdb_id("tt4154796").await.unwrap_err();
    assert_no_key(&err);
}
