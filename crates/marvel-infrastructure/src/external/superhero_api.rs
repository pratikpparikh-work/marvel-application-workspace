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
}

#[async_trait]
impl ExternalApiClient for SuperheroApiClientImpl {
    async fn fetch_character(&self, id: &str) -> AppResult<SuperheroCharacter> {
        let url = format!("{}/{}/{}", self.base_url, self.access_token, id);
        let character: SuperheroCharacter = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::external(format!("HTTP request failed: {}", e)))?
            .json()
            .await
            .map_err(|e| AppError::external(format!("Failed to parse response: {}", e)))?;
        Ok(character)
    }

    async fn search_characters(&self, query: &str) -> AppResult<Vec<SuperheroCharacter>> {
        let url = format!("{}/{}/search/{}", self.base_url, self.access_token, query);
        let response: serde_json::Value = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::external(format!("HTTP request failed: {}", e)))?
            .json()
            .await
            .map_err(|e| AppError::external(format!("Failed to parse response: {}", e)))?;

        let results = response
            .get("results")
            .and_then(|v| v.as_array())
            .ok_or_else(|| AppError::external("Search response missing 'results' field"))?;

        let mut characters = Vec::new();
        for result in results {
            let character: SuperheroCharacter = serde_json::from_value(result.clone())
                .map_err(|e| AppError::external(format!("Failed to parse character: {}", e)))?;
            characters.push(character);
        }
        Ok(characters)
    }
}
