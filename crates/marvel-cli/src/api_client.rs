use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: u64,
    pub user: LoginUser,
}

#[derive(Debug, Deserialize)]
pub struct LoginUser {
    pub id: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Deserialize)]
pub struct CharacterResponse {
    pub id: String,
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: String,
    pub status: String,
    #[serde(default)]
    pub powers: Vec<PowerSummary>,
    pub appearances_count: usize,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub releases: Option<ReleaseTagSummary>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseTagSummary {
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub reused: u64,
    #[serde(default)]
    pub tagged: u64,
    #[serde(default)]
    pub omdb_calls: u64,
    #[serde(default)]
    pub failed: bool,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncReport {
    pub kind: String,
    pub outcome: String,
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
    #[serde(default)]
    pub messages: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SyncRun {
    pub kind: String,
    pub status: String,
    pub started_at: String,
    #[serde(default)]
    pub total: u64,
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub updated: u64,
    #[serde(default)]
    pub failed: u64,
    #[serde(default)]
    pub pending: u64,
    #[serde(default)]
    pub omdb_calls: u64,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseStatus {
    pub omdb_configured: bool,
    pub comic_source: Option<String>,
    pub omdb_calls_today: u64,
    pub omdb_daily_budget: u64,
    #[serde(default)]
    pub last_success: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub running: Vec<String>,
    #[serde(default)]
    pub recent_runs: Vec<SyncRun>,
}

#[derive(Debug, Deserialize)]
pub struct MovieCandidate {
    pub imdb_id: String,
    pub title: String,
    pub year: String,
    pub in_catalog: bool,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct PowerSummary {
    pub id: String,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Deserialize)]
pub struct PaginatedCharacters {
    pub data: Vec<CharacterResponse>,
    pub page: u64,
    pub limit: u64,
    pub total: u64,
}

pub struct ApiClient {
    base_url: String,
    client: reqwest::Client,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn login(
        &self,
        email: &str,
        password: &str,
    ) -> Result<LoginResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/api/v1/auth/login", self.base_url);
        let req = LoginRequest {
            email: email.to_string(),
            password: password.to_string(),
        };
        let resp = self
            .client
            .post(&url)
            .json(&req)
            .send()
            .await?
            .error_for_status()?;
        let data: LoginResponse = resp.json().await?;
        Ok(data)
    }

    pub async fn logout(
        &self,
        access_token: &str,
        refresh_token: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let url = format!("{}/api/v1/auth/logout", self.base_url);
        self.client
            .post(&url)
            .bearer_auth(access_token)
            .json(&serde_json::json!({ "refresh_token": refresh_token }))
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }

    pub async fn sync_by_id(
        &self,
        token: &str,
        id: &str,
        skip_releases: bool,
    ) -> Result<CharacterResponse, Box<dyn std::error::Error>> {
        let url = format!(
            "{}/api/v1/sync/id/{}?skip_releases={}",
            self.base_url, id, skip_releases
        );
        let resp = self
            .client
            .get(&url)
            .bearer_auth(token)
            .send()
            .await?
            .error_for_status()?;
        let data: CharacterResponse = resp.json().await?;
        Ok(data)
    }

    pub async fn search_and_sync(
        &self,
        token: &str,
        query: &str,
        skip_releases: bool,
    ) -> Result<Vec<CharacterResponse>, Box<dyn std::error::Error>> {
        let query_string = serde_urlencoded::to_string([
            ("q", query.to_string()),
            ("skip_releases", skip_releases.to_string()),
        ])?;
        let url = format!("{}/api/v1/sync/search?{}", self.base_url, query_string);
        let resp = self
            .client
            .get(&url)
            .bearer_auth(token)
            .send()
            .await?
            .error_for_status()?;
        let data: Vec<CharacterResponse> = resp.json().await?;
        Ok(data)
    }

    pub async fn list_characters(
        &self,
        token: &str,
        page: u64,
        limit: u64,
        search: Option<&str>,
    ) -> Result<PaginatedCharacters, Box<dyn std::error::Error>> {
        let mut params: Vec<(&str, String)> =
            vec![("page", page.to_string()), ("limit", limit.to_string())];
        if let Some(q) = search {
            params.push(("search", q.to_string()));
        }
        let query_string = serde_urlencoded::to_string(&params)?;
        let url = format!("{}/api/v1/characters?{}", self.base_url, query_string);

        let resp = self
            .client
            .get(&url)
            .bearer_auth(token)
            .send()
            .await?
            .error_for_status()?;
        let data: PaginatedCharacters = resp.json().await?;
        Ok(data)
    }
}

impl ApiClient {
    pub async fn list_releases(
        &self,
        token: &str,
        start: chrono::NaiveDate,
        end: chrono::NaiveDate,
        kind: &str,
        variants: bool,
        query: Option<&str>,
    ) -> Result<crate::releases::ReleaseList, Box<dyn std::error::Error>> {
        let mut params: Vec<(&str, String)> = vec![
            ("start", start.to_string()),
            ("end", end.to_string()),
            ("kind", kind.to_string()),
            ("variants", variants.to_string()),
        ];
        if let Some(q) = query {
            params.push(("q", q.to_string()));
        }
        let url = format!(
            "{}/api/v1/releases?{}",
            self.base_url,
            serde_urlencoded::to_string(&params)?
        );
        let resp = self.client.get(&url).bearer_auth(token).send().await?;
        json_or_error(resp).await
    }
}

impl ApiClient {
    pub async fn sync_movies(
        &self,
        token: &str,
        imdb_id: Option<&str>,
        force: bool,
        delay_seconds: u64,
    ) -> Result<SyncReport, Box<dyn std::error::Error>> {
        let mut params: Vec<(&str, String)> = vec![
            ("force", force.to_string()),
            ("delay_seconds", delay_seconds.to_string()),
        ];
        if let Some(id) = imdb_id {
            params.push(("imdb_id", id.to_string()));
        }
        let url = format!(
            "{}/api/v1/sync/releases/movies?{}",
            self.base_url,
            serde_urlencoded::to_string(&params)?
        );
        let resp = self.client.post(&url).bearer_auth(token).send().await?;
        json_or_error(resp).await
    }

    pub async fn sync_comics(
        &self,
        token: &str,
        start: Option<chrono::NaiveDate>,
        end: Option<chrono::NaiveDate>,
    ) -> Result<SyncReport, Box<dyn std::error::Error>> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(s) = start {
            params.push(("start", s.to_string()));
        }
        if let Some(e) = end {
            params.push(("end", e.to_string()));
        }
        let url = format!(
            "{}/api/v1/sync/releases/comics?{}",
            self.base_url,
            serde_urlencoded::to_string(&params)?
        );
        let resp = self.client.post(&url).bearer_auth(token).send().await?;
        json_or_error(resp).await
    }

    pub async fn release_status(
        &self,
        token: &str,
    ) -> Result<ReleaseStatus, Box<dyn std::error::Error>> {
        let url = format!("{}/api/v1/sync/releases/status", self.base_url);
        let resp = self.client.get(&url).bearer_auth(token).send().await?;
        json_or_error(resp).await
    }

    pub async fn discover_movies(
        &self,
        token: &str,
        year: i32,
    ) -> Result<Vec<MovieCandidate>, Box<dyn std::error::Error>> {
        let url = format!(
            "{}/api/v1/sync/releases/discover?year={}",
            self.base_url, year
        );
        let resp = self.client.get(&url).bearer_auth(token).send().await?;
        json_or_error(resp).await
    }
}

pub async fn json_or_error<T: serde::de::DeserializeOwned>(
    resp: reqwest::Response,
) -> Result<T, Box<dyn std::error::Error>> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp.json().await?);
    }
    let body: serde_json::Value = resp.json().await.unwrap_or(serde_json::Value::Null);
    let message = body["error"]["message"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| status.to_string());
    Err(format!("HTTP {}: {}", status.as_u16(), message).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_login_response_deserialization() {
        let json = r#"{
            "access_token": "abc123",
            "refresh_token": "def456",
            "expires_in": 3600,
            "user": {
                "id": "550e8400-e29b-41d4-a716-446655440000",
                "email": "user@example.com",
                "role": "admin"
            }
        }"#;
        let resp: LoginResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.access_token, "abc123");
        assert_eq!(resp.refresh_token, "def456");
        assert_eq!(resp.expires_in, 3600);
        assert_eq!(resp.user.id, "550e8400-e29b-41d4-a716-446655440000");
        assert_eq!(resp.user.email, "user@example.com");
        assert_eq!(resp.user.role, "admin");
    }

    #[test]
    fn test_login_response_missing_expires_in() {
        let json = r#"{
            "access_token": "abc123",
            "refresh_token": "def456",
            "user": {
                "id": "550e8400-e29b-41d4-a716-446655440000",
                "email": "user@example.com",
                "role": "admin"
            }
        }"#;
        let resp: LoginResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.expires_in, 0);
    }

    #[test]
    fn test_character_response_deserialization() {
        let json = r#"{
            "id": "550e8400-e29b-41d4-a716-446655440000",
            "alias": "Spider-Man",
            "real_name": "Peter Parker",
            "description": "Your friendly neighborhood Spider-Man",
            "alignment": "hero",
            "status": "active",
            "affiliation": null,
            "powers": [
                {"id": "550e8400-e29b-41d4-a716-446655440010", "name": "Strength", "category": "physical"}
            ],
            "appearances_count": 3,
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-01-01T00:00:00Z"
        }"#;
        let resp: CharacterResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.alias, "Spider-Man");
        assert_eq!(resp.real_name, "Peter Parker");
        assert_eq!(resp.alignment, "hero");
        assert_eq!(resp.status, "active");
        assert_eq!(resp.powers.len(), 1);
        assert_eq!(resp.powers[0].name, "Strength");
        assert_eq!(resp.appearances_count, 3);
    }

    #[test]
    fn test_paginated_characters_deserialization() {
        let json = r#"{
            "data": [
                {
                    "id": "550e8400-e29b-41d4-a716-446655440000",
                    "alias": "Spider-Man",
                    "real_name": "Peter Parker",
                    "description": null,
                    "alignment": "hero",
                    "status": "active",
                    "affiliation": null,
                    "powers": [],
                    "appearances_count": 0,
                    "created_at": "2024-01-01T00:00:00Z",
                    "updated_at": "2024-01-01T00:00:00Z"
                }
            ],
            "page": 1,
            "limit": 20,
            "total": 1
        }"#;
        let resp: PaginatedCharacters = serde_json::from_str(json).unwrap();
        assert_eq!(resp.page, 1);
        assert_eq!(resp.limit, 20);
        assert_eq!(resp.total, 1);
        assert_eq!(resp.data.len(), 1);
        assert_eq!(resp.data[0].alias, "Spider-Man");
    }

    #[test]
    fn test_api_client_new() {
        let client = ApiClient::new("http://localhost:8080/");
        assert_eq!(client.base_url, "http://localhost:8080");
    }

    #[test]
    fn test_api_client_new_no_trailing_slash() {
        let client = ApiClient::new("http://localhost:8080");
        assert_eq!(client.base_url, "http://localhost:8080");
    }
}
