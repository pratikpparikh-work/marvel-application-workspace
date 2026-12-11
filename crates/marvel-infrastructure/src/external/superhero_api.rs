use async_trait::async_trait;
use marvel_application::{ExternalApiClient, SuperheroCharacter};
use marvel_core::{AppError, AppResult};

const BASE_URL: &str = "https://superheroapi.com/api";

#[derive(Clone)]
pub struct SuperheroApiClientImpl {
    base_url: String,
    access_token: String,
    client: reqwest::Client,
}

impl SuperheroApiClientImpl {
    pub fn new(access_token: String) -> Self {
        Self {
            base_url: BASE_URL.to_string(),
            access_token,
            client: reqwest::Client::new(),
        }
    }

    async fn get_json(&self, path: &str) -> AppResult<serde_json::Value> {
        let url = format!("{}/{}/{}", self.base_url, self.access_token, path);
        let body: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::external(format!("HTTP request failed: {}", e.without_url())))?
            .json()
            .await
            .map_err(|e| {
                AppError::external(format!("Failed to parse response: {}", e.without_url()))
            })?;
        Ok(body)
    }
}

fn api_error_message(body: &serde_json::Value) -> Option<String> {
    (body.get("response").and_then(|v| v.as_str()) == Some("error")).then(|| {
        body.get("error")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown error")
            .to_string()
    })
}

#[async_trait]
impl ExternalApiClient for SuperheroApiClientImpl {
    async fn fetch_character(&self, id: &str) -> AppResult<SuperheroCharacter> {
        let body = self.get_json(id).await?;
        if let Some(message) = api_error_message(&body) {
            return Err(AppError::not_found(format!(
                "Superhero API character {}: {}",
                id, message
            )));
        }
        serde_json::from_value(body)
            .map_err(|e| AppError::external(format!("Failed to parse character: {}", e)))
    }

    async fn search_characters(&self, query: &str) -> AppResult<Vec<SuperheroCharacter>> {
        let body = self.get_json(&format!("search/{}", query)).await?;
        if let Some(message) = api_error_message(&body) {
            if message.contains("not found") {
                return Ok(Vec::new());
            }
            return Err(AppError::external(format!(
                "Superhero API error: {}",
                message
            )));
        }

        let results = body
            .get("results")
            .and_then(|v| v.as_array())
            .ok_or_else(|| AppError::external("Search response missing 'results' field"))?;

        results
            .iter()
            .map(|result| {
                serde_json::from_value(result.clone())
                    .map_err(|e| AppError::external(format!("Failed to parse character: {}", e)))
            })
            .collect()
    }
}
