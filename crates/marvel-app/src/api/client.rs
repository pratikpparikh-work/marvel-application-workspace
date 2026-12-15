use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::types::*;

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    base_url: String,
    token: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            token: None,
        }
    }

    pub fn with_base_url(base_url: &str) -> Self {
        Self::new(base_url.to_string())
    }

    pub fn with_token(&self, token: String) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
            token: Some(token),
        }
    }

    pub fn update_token(&self, token: Option<String>) -> Self {
        Self {
            client: self.client.clone(),
            base_url: self.base_url.clone(),
            token,
        }
    }

    pub fn set_token(&mut self, token: String) {
        self.token = Some(token);
    }

    pub fn clear_token(&mut self) {
        self.token = None;
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    async fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, String> {
        if response.status().is_success() {
            response.json::<T>().await.map_err(|e| e.to_string())
        } else {
            let status = response.status();
            match response.json::<ErrorResponse>().await {
                Ok(err) => {
                    if err.error.details.is_empty() {
                        Err(format!("{}: {}", err.error.code, err.error.message))
                    } else {
                        let details: Vec<String> = err
                            .error
                            .details
                            .iter()
                            .map(|d| format!("{}: {}", d.field, d.message))
                            .collect();
                        Err(format!(
                            "{}: {} ({})",
                            err.error.code,
                            err.error.message,
                            details.join(", ")
                        ))
                    }
                }
                Err(_) => Err(format!("HTTP {}: request failed", status.as_u16())),
            }
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.client.get(&url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(|e| e.to_string())?;
        self.handle_response(response).await
    }

    async fn post<T: DeserializeOwned, R: Serialize>(
        &self,
        path: &str,
        body: &R,
    ) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.client.post(&url).json(body);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(|e| e.to_string())?;
        self.handle_response(response).await
    }

    async fn put<T: DeserializeOwned, R: Serialize>(
        &self,
        path: &str,
        body: &R,
    ) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.client.put(&url).json(body);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(|e| e.to_string())?;
        self.handle_response(response).await
    }

    async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self.client.delete(&url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let response = request.send().await.map_err(|e| e.to_string())?;
        self.handle_response(response).await
    }

    fn release_query(
        start: chrono::NaiveDate,
        end: chrono::NaiveDate,
        kind: &str,
        variants: bool,
        character_id: Option<&str>,
    ) -> String {
        let mut q = format!("start={start}&end={end}&kind={kind}&variants={variants}");
        if let Some(id) = character_id {
            q.push_str(&format!("&character_id={}", encode_query(id)));
        }
        q
    }

    pub async fn list_releases(
        &self,
        start: chrono::NaiveDate,
        end: chrono::NaiveDate,
        kind: &str,
        variants: bool,
        character_id: Option<&str>,
    ) -> Result<ReleaseList, String> {
        let q = Self::release_query(start, end, kind, variants, character_id);
        self.get(&format!("/api/v1/releases?{q}")).await
    }

    pub async fn release_summary(
        &self,
        start: chrono::NaiveDate,
        end: chrono::NaiveDate,
        kind: &str,
        variants: bool,
        character_id: Option<&str>,
    ) -> Result<ReleaseSummary, String> {
        let q = Self::release_query(start, end, kind, variants, character_id);
        self.get(&format!("/api/v1/releases/summary?{q}")).await
    }

    pub async fn get_release(&self, id: &str) -> Result<Release, String> {
        self.get(&format!("/api/v1/releases/{}", encode_query(id)))
            .await
    }

    pub async fn character_releases(&self, character_id: &str) -> Result<ReleaseList, String> {
        self.get(&format!(
            "/api/v1/characters/{}/releases",
            encode_query(character_id)
        ))
        .await
    }

    pub async fn health(&self) -> Result<serde_json::Value, String> {
        self.get("/api/v1/health").await
    }

    pub async fn login(&self, email: &str, password: &str) -> Result<LoginResponse, String> {
        self.post(
            "/api/v1/auth/login",
            &LoginRequest {
                email: email.to_string(),
                password: password.to_string(),
            },
        )
        .await
    }

    pub async fn register(&self, email: &str, password: &str) -> Result<RegisterResponse, String> {
        self.post(
            "/api/v1/auth/register",
            &RegisterRequest {
                email: email.to_string(),
                password: password.to_string(),
            },
        )
        .await
    }

    pub async fn logout(&self) -> Result<serde_json::Value, String> {
        self.post("/api/v1/auth/logout", &serde_json::json!({}))
            .await
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<RefreshResponse, String> {
        self.post(
            "/api/v1/auth/refresh",
            &RefreshRequest {
                refresh_token: refresh_token.to_string(),
            },
        )
        .await
    }

    pub async fn list_characters(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<CharacterResponse>, String> {
        self.get(&format!("/api/v1/characters?page={}&limit={}", page, limit))
            .await
    }

    pub async fn search_characters(
        &self,
        query: &CharacterQuery,
    ) -> Result<Paginated<CharacterResponse>, String> {
        let mut path = format!(
            "/api/v1/characters?page={}&limit={}",
            query.page.max(1),
            query.limit.max(1)
        );
        if let Some(search) = query
            .search
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            path.push_str(&format!("&search={}", encode_query(search)));
        }
        if let Some(alignment) = query.alignment.as_deref().filter(|a| !a.is_empty()) {
            path.push_str(&format!("&alignment={}", encode_query(alignment)));
        }
        if let Some(team_id) = query.team_id.as_deref().filter(|t| !t.is_empty()) {
            path.push_str(&format!("&team_id={}", encode_query(team_id)));
        }
        self.get(&path).await
    }

    pub async fn search_teams(
        &self,
        search: &str,
        limit: u64,
    ) -> Result<Paginated<TeamResponse>, String> {
        self.get(&format!(
            "/api/v1/teams?page=1&limit={}&search={}",
            limit.max(1),
            encode_query(search.trim())
        ))
        .await
    }

    pub async fn sync_search(&self, query: &str) -> Result<Vec<CharacterResponse>, String> {
        self.get(&format!(
            "/api/v1/sync/search?q={}",
            encode_query(query.trim())
        ))
        .await
    }

    pub async fn get_character(&self, id: &str) -> Result<CharacterResponse, String> {
        self.get(&format!("/api/v1/characters/{}", id)).await
    }

    pub async fn create_character(
        &self,
        req: &CreateCharacterRequest,
    ) -> Result<CharacterResponse, String> {
        self.post("/api/v1/characters", req).await
    }

    pub async fn update_character(
        &self,
        id: &str,
        req: &UpdateCharacterRequest,
    ) -> Result<CharacterResponse, String> {
        self.put(&format!("/api/v1/characters/{}", id), req).await
    }

    pub async fn delete_character(&self, id: &str) -> Result<DeleteResponse, String> {
        self.delete(&format!("/api/v1/characters/{}", id)).await
    }

    pub async fn list_teams(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<TeamResponse>, String> {
        self.get(&format!("/api/v1/teams?page={}&limit={}", page, limit))
            .await
    }

    pub async fn get_team(&self, id: &str) -> Result<TeamResponse, String> {
        self.get(&format!("/api/v1/teams/{}", id)).await
    }

    pub async fn create_team(&self, req: &CreateTeamRequest) -> Result<TeamResponse, String> {
        self.post("/api/v1/teams", req).await
    }

    pub async fn update_team(
        &self,
        id: &str,
        req: &UpdateTeamRequest,
    ) -> Result<TeamResponse, String> {
        self.put(&format!("/api/v1/teams/{}", id), req).await
    }

    pub async fn delete_team(&self, id: &str) -> Result<DeleteResponse, String> {
        self.delete(&format!("/api/v1/teams/{}", id)).await
    }

    pub async fn list_powers(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<PowerResponse>, String> {
        self.get(&format!("/api/v1/powers?page={}&limit={}", page, limit))
            .await
    }

    pub async fn get_power(&self, id: &str) -> Result<PowerResponse, String> {
        self.get(&format!("/api/v1/powers/{}", id)).await
    }

    pub async fn create_power(&self, req: &CreatePowerRequest) -> Result<PowerResponse, String> {
        self.post("/api/v1/powers", req).await
    }

    pub async fn update_power(
        &self,
        id: &str,
        req: &UpdatePowerRequest,
    ) -> Result<PowerResponse, String> {
        self.put(&format!("/api/v1/powers/{}", id), req).await
    }

    pub async fn delete_power(&self, id: &str) -> Result<DeleteResponse, String> {
        self.delete(&format!("/api/v1/powers/{}", id)).await
    }

    pub async fn list_favorites(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<CharacterSummary>, String> {
        self.get(&format!("/api/v1/favorites?page={}&limit={}", page, limit))
            .await
    }

    pub async fn add_favorite(&self, character_id: &str) -> Result<(), String> {
        self.post::<serde_json::Value, _>(
            &format!("/api/v1/favorites/{}", character_id),
            &serde_json::json!({}),
        )
        .await
        .map(|_| ())
    }

    pub async fn remove_favorite(&self, character_id: &str) -> Result<(), String> {
        self.delete::<serde_json::Value>(&format!("/api/v1/favorites/{}", character_id))
            .await
            .map(|_| ())
    }

    pub async fn list_rosters(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<RosterResponse>, String> {
        self.get(&format!("/api/v1/rosters?page={}&limit={}", page, limit))
            .await
    }

    pub async fn get_roster(&self, id: &str) -> Result<RosterResponse, String> {
        self.get(&format!("/api/v1/rosters/{}", id)).await
    }

    pub async fn create_roster(&self, req: &CreateRosterRequest) -> Result<RosterResponse, String> {
        self.post("/api/v1/rosters", req).await
    }

    pub async fn update_roster(
        &self,
        id: &str,
        req: &UpdateRosterRequest,
    ) -> Result<RosterResponse, String> {
        self.put(&format!("/api/v1/rosters/{}", id), req).await
    }

    pub async fn delete_roster(&self, id: &str) -> Result<DeleteResponse, String> {
        self.delete(&format!("/api/v1/rosters/{}", id)).await
    }

    pub async fn add_roster_character(
        &self,
        roster_id: &str,
        req: &AddRosterCharacterRequest,
    ) -> Result<serde_json::Value, String> {
        self.post(&format!("/api/v1/rosters/{}/characters", roster_id), req)
            .await
    }

    pub async fn remove_roster_character(
        &self,
        roster_id: &str,
        character_id: &str,
    ) -> Result<serde_json::Value, String> {
        self.delete(&format!(
            "/api/v1/rosters/{}/characters/{}",
            roster_id, character_id
        ))
        .await
    }
}

pub fn encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::encode_query;

    #[test]
    fn encodes_query_values() {
        assert_eq!(encode_query("spider man"), "spider%20man");
        assert_eq!(encode_query("a&b=c"), "a%26b%3Dc");
        assert_eq!(encode_query("Iron-Man_2"), "Iron-Man_2");
    }
}
