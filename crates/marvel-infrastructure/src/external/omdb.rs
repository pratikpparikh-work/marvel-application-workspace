use std::time::Duration;

use async_trait::async_trait;
use chrono::NaiveDate;
use serde_json::Value;

use marvel_application::{MetadataError, MovieCandidate, MovieMetadata, MovieMetadataClient};

#[derive(Debug, Clone)]
pub struct OmdbSettings {
    pub base_url: String,
    pub api_key: String,
    pub timeout: Duration,
    pub max_retries: u32,
    pub backoff_base: Duration,
}

#[derive(Clone)]
pub struct OmdbClient {
    settings: OmdbSettings,
    client: reqwest::Client,
}

pub fn redact(message: &str, key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        message.to_string()
    } else {
        message.replace(key, "***")
    }
}

fn text(v: &Value, field: &str) -> Option<String> {
    v.get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "N/A")
        .map(str::to_string)
}

pub fn parse_released(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%d %b %Y").ok()
}

pub fn parse_runtime(s: &str) -> Option<i32> {
    s.split_whitespace().next()?.parse().ok()
}

pub fn classify_error(message: &str) -> MetadataError {
    let lower = message.to_lowercase();
    if lower.contains("invalid api key") || lower.contains("no api key") {
        MetadataError::InvalidKey
    } else if lower.contains("request limit") {
        MetadataError::RateLimited
    } else if lower.contains("not found") || lower.contains("incorrect imdb id") {
        MetadataError::NotFound(message.to_string())
    } else {
        MetadataError::Invalid(message.to_string())
    }
}

fn check_response(body: &Value) -> Result<(), MetadataError> {
    match body.get("Response").and_then(Value::as_str) {
        Some("True") => Ok(()),
        Some(_) => Err(classify_error(
            body.get("Error")
                .and_then(Value::as_str)
                .unwrap_or("unknown OMDb error"),
        )),
        None => Err(MetadataError::Invalid("missing Response field".into())),
    }
}

pub fn parse_movie(body: &Value) -> Result<MovieMetadata, MetadataError> {
    check_response(body)?;
    let imdb_id = text(body, "imdbID").ok_or_else(|| MetadataError::Invalid("no imdbID".into()))?;
    let title = text(body, "Title").ok_or_else(|| MetadataError::Invalid("no Title".into()))?;
    Ok(MovieMetadata {
        imdb_id,
        title,
        released: text(body, "Released").as_deref().and_then(parse_released),
        runtime_minutes: text(body, "Runtime").as_deref().and_then(parse_runtime),
        rated: text(body, "Rated"),
        director: text(body, "Director"),
        genres: text(body, "Genre")
            .map(|g| {
                g.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default(),
        plot: text(body, "Plot"),
        poster_url: text(body, "Poster").filter(|p| p.starts_with("http")),
        imdb_rating: text(body, "imdbRating").and_then(|r| r.parse().ok()),
    })
}

pub fn parse_search(body: &Value) -> Result<Vec<MovieCandidate>, MetadataError> {
    match check_response(body) {
        Ok(()) => {}
        Err(MetadataError::NotFound(_)) => return Ok(Vec::new()),
        Err(e) => return Err(e),
    }
    let items = body
        .get("Search")
        .and_then(Value::as_array)
        .ok_or_else(|| MetadataError::Invalid("no Search array".into()))?;
    Ok(items
        .iter()
        .filter_map(|item| {
            Some(MovieCandidate {
                imdb_id: text(item, "imdbID")?,
                title: text(item, "Title")?,
                year: text(item, "Year").unwrap_or_default(),
                poster_url: text(item, "Poster").filter(|p| p.starts_with("http")),
                in_catalog: false,
            })
        })
        .collect())
}

impl OmdbClient {
    pub fn new(settings: OmdbSettings) -> Self {
        let client = reqwest::Client::builder()
            .timeout(settings.timeout)
            .connect_timeout(settings.timeout)
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { settings, client }
    }

    fn backoff(&self, attempt: u32) -> Duration {
        let base = self.settings.backoff_base.as_millis() as u64;
        let exp = base.saturating_mul(1u64 << attempt.min(10));
        let jitter = if base > 0 {
            rand::random::<u64>() % (base / 2 + 1)
        } else {
            0
        };
        Duration::from_millis(exp + jitter)
    }

    async fn get(&self, params: &[(&str, String)]) -> Result<Value, MetadataError> {
        let key = &self.settings.api_key;
        let mut last_error = MetadataError::Transient("no attempt made".into());
        for attempt in 0..=self.settings.max_retries {
            if attempt > 0 {
                tokio::time::sleep(self.backoff(attempt - 1)).await;
            }
            let mut query: Vec<(&str, String)> = params.to_vec();
            query.push(("apikey", key.clone()));
            let url = reqwest::Url::parse_with_params(&self.settings.base_url, &query)
                .map_err(|e| MetadataError::Invalid(format!("bad OMDb base URL: {}", e)))?;
            let result = self.client.get(url).send().await;
            let response = match result {
                Ok(r) => r,
                Err(e) => {
                    last_error =
                        MetadataError::Transient(redact(&e.without_url().to_string(), key));
                    tracing::warn!(attempt, error = %last_error, "OMDb request failed");
                    continue;
                }
            };
            let status = response.status();
            if status.is_server_error() {
                last_error = MetadataError::Transient(format!("OMDb returned HTTP {}", status));
                tracing::warn!(attempt, %status, "OMDb server error");
                continue;
            }
            let body: Value = match response.json().await {
                Ok(v) => v,
                Err(e) => {
                    let message = redact(&e.without_url().to_string(), key);
                    if status.is_success() {
                        return Err(MetadataError::Invalid(message));
                    }
                    return Err(match status.as_u16() {
                        401 => MetadataError::InvalidKey,
                        429 => MetadataError::RateLimited,
                        _ => MetadataError::Invalid(format!("HTTP {}: {}", status, message)),
                    });
                }
            };
            return Ok(body);
        }
        Err(last_error)
    }
}

#[async_trait]
impl MovieMetadataClient for OmdbClient {
    async fn fetch_by_imdb_id(&self, imdb_id: &str) -> Result<MovieMetadata, MetadataError> {
        let body = self
            .get(&[("i", imdb_id.to_string()), ("plot", "short".to_string())])
            .await?;
        parse_movie(&body)
    }

    async fn search(
        &self,
        query: &str,
        year: Option<i32>,
    ) -> Result<Vec<MovieCandidate>, MetadataError> {
        let mut params = vec![("s", query.to_string()), ("type", "movie".to_string())];
        if let Some(y) = year {
            params.push(("y", y.to_string()));
        }
        let body = self.get(&params).await?;
        parse_search(&body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn full_movie() -> Value {
        json!({
            "Title": "Guardians of the Galaxy Vol. 2", "Year": "2017", "Rated": "PG-13",
            "Released": "05 May 2017", "Runtime": "136 min",
            "Genre": "Action, Adventure, Comedy", "Director": "James Gunn",
            "Plot": "The Guardians struggle to keep together.",
            "Poster": "https://m.media-amazon.com/images/M/x.jpg",
            "imdbRating": "7.6", "imdbID": "tt3896198", "Type": "movie", "Response": "True"
        })
    }

    #[test]
    fn parses_a_full_movie() {
        let m = parse_movie(&full_movie()).unwrap();
        assert_eq!(m.imdb_id, "tt3896198");
        assert_eq!(m.released, NaiveDate::from_ymd_opt(2017, 5, 5));
        assert_eq!(m.runtime_minutes, Some(136));
        assert_eq!(m.genres, vec!["Action", "Adventure", "Comedy"]);
        assert_eq!(m.imdb_rating, Some(7.6));
        assert_eq!(m.director.as_deref(), Some("James Gunn"));
    }

    #[test]
    fn na_fields_become_none() {
        let body = json!({
            "Title": "Avengers: Secret Wars", "Released": "N/A", "Runtime": "N/A",
            "Rated": "N/A", "Genre": "N/A", "Director": "N/A", "Plot": "N/A",
            "Poster": "N/A", "imdbRating": "N/A", "imdbID": "tt21361444", "Response": "True"
        });
        let m = parse_movie(&body).unwrap();
        assert_eq!(m.released, None);
        assert_eq!(m.runtime_minutes, None);
        assert_eq!(m.rated, None);
        assert!(m.genres.is_empty());
        assert_eq!(m.poster_url, None);
        assert_eq!(m.imdb_rating, None);
    }

    #[test]
    fn response_false_maps_errors() {
        let err = |msg: &str| parse_movie(&json!({"Response": "False", "Error": msg})).unwrap_err();
        assert!(matches!(
            err("Movie not found!"),
            MetadataError::NotFound(_)
        ));
        assert!(matches!(
            err("Incorrect IMDb ID."),
            MetadataError::NotFound(_)
        ));
        assert_eq!(err("Invalid API key!"), MetadataError::InvalidKey);
        assert_eq!(err("Request limit reached!"), MetadataError::RateLimited);
        assert!(matches!(err("Something else"), MetadataError::Invalid(_)));
    }

    #[test]
    fn malformed_dates_are_ignored() {
        assert_eq!(parse_released("2017-05-05"), None);
        assert_eq!(parse_released("31 Feb 2017"), None);
        assert_eq!(parse_runtime("abc"), None);
    }

    #[test]
    fn search_not_found_is_empty() {
        assert!(
            parse_search(&json!({"Response": "False", "Error": "Movie not found!"}))
                .unwrap()
                .is_empty()
        );
        let found = parse_search(&json!({"Response": "True", "Search": [
            {"Title": "Avengers: Secret Wars", "Year": "2027", "imdbID": "tt21361444", "Poster": "N/A"}
        ]}))
        .unwrap();
        assert_eq!(found[0].imdb_id, "tt21361444");
        assert_eq!(found[0].poster_url, None);
    }

    #[test]
    fn redact_removes_the_key() {
        assert_eq!(
            redact("GET /?apikey=fake-key-123&i=tt1 failed", "fake-key-123"),
            "GET /?apikey=***&i=tt1 failed"
        );
        assert_eq!(redact("nothing here", ""), "nothing here");
    }
}
