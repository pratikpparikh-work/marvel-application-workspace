use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CharacterSummary {
    pub id: String,
    pub alias: String,
    pub real_name: String,
    pub alignment: String,
    pub status: String,
    #[serde(default)]
    pub image_url: Option<String>,
}

impl From<CharacterResponse> for CharacterSummary {
    fn from(c: CharacterResponse) -> Self {
        Self {
            id: c.id,
            alias: c.alias,
            real_name: c.real_name,
            alignment: c.alignment,
            status: c.status,
            image_url: c.image_url,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PowerSummary {
    pub id: String,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TeamSummary {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CharacterResponse {
    pub id: String,
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: String,
    pub status: String,
    pub affiliation: Option<TeamSummary>,
    pub powers: Vec<PowerSummary>,
    pub appearances_count: usize,
    #[serde(default)]
    pub image_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub page: u64,
    pub limit: u64,
    pub total: u64,
}

impl<T> Paginated<T> {
    pub fn total_pages(&self) -> u64 {
        if self.limit == 0 {
            return 0;
        }
        self.total.div_ceil(self.limit)
    }

    pub fn has_next(&self) -> bool {
        self.page < self.total_pages()
    }

    pub fn has_prev(&self) -> bool {
        self.page > 1
    }

    pub fn map<U, F: Fn(T) -> U>(self, f: F) -> Paginated<U> {
        Paginated {
            data: self.data.into_iter().map(f).collect(),
            page: self.page,
            limit: self.limit,
            total: self.total,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TeamResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub characters_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PowerResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub category: String,
    pub characters_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub user: UserSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub id: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RosterResponse {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub characters: Vec<CharacterSummary>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCharacterRequest {
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: String,
    pub status: String,
    pub affiliation_id: Option<String>,
    pub power_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTeamRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePowerRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRosterRequest {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCharacterRequest {
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: String,
    pub status: String,
    pub affiliation_id: Option<String>,
    pub power_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTeamRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePowerRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRosterRequest {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddRosterCharacterRequest {
    pub character_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceResponse {
    pub id: String,
    pub character_id: String,
    pub title: String,
    pub media_type: String,
    pub release_date: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAppearanceRequest {
    pub title: String,
    pub media_type: String,
    pub release_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    pub details: Vec<ErrorDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorDetail {
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshResponse {
    pub access_token: String,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteResponse {
    pub character_id: String,
    pub character: Option<CharacterSummary>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteResponse {
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RosterCharacterResponse {
    pub roster_id: String,
    pub character_id: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharacterQuery {
    pub page: u64,
    pub limit: u64,
    pub search: Option<String>,
    pub alignment: Option<String>,
    pub team_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseCharacter {
    pub id: String,
    pub alias: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub release_date: String,
    pub status: String,
    #[serde(default)]
    pub date_may_change: bool,
    pub source: String,
    pub external_id: String,
    pub image_url: Option<String>,
    pub description: Option<String>,
    pub series: Option<String>,
    pub issue_number: Option<String>,
    #[serde(default)]
    pub is_variant: bool,
    #[serde(default)]
    pub creators: Vec<String>,
    pub price_cents: Option<i32>,
    pub foc_date: Option<String>,
    pub imdb_id: Option<String>,
    pub imdb_url: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub rated: Option<String>,
    pub director: Option<String>,
    #[serde(default)]
    pub genres: Vec<String>,
    pub imdb_rating: Option<f64>,
    pub sync_state: String,
    #[serde(default)]
    pub characters: Vec<ReleaseCharacter>,
    #[serde(default)]
    pub previous_date: Option<String>,
}

impl Release {
    pub fn is_movie(&self) -> bool {
        self.kind == "movie"
    }

    pub fn date(&self) -> Option<chrono::NaiveDate> {
        chrono::NaiveDate::parse_from_str(&self.release_date, "%Y-%m-%d").ok()
    }

    pub fn price_label(&self) -> Option<String> {
        self.price_cents
            .map(|c| format!("${}.{:02}", c / 100, c % 100))
    }

    pub fn runtime_label(&self) -> Option<String> {
        self.runtime_minutes
            .map(|m| format!("{}h {:02}m", m / 60, m % 60))
    }

    pub fn subtitle(&self) -> Option<String> {
        if self.is_movie() {
            self.director.clone().map(|d| format!("Dir. {d}"))
        } else if self.creators.is_empty() {
            None
        } else {
            Some(self.creators.join(", "))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseList {
    pub start: String,
    pub end: String,
    pub kind: String,
    pub variants: bool,
    pub count: usize,
    #[serde(default)]
    pub truncated: bool,
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayCount {
    pub date: String,
    pub comics: u64,
    pub movies: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseSummary {
    pub start: String,
    pub end: String,
    pub kind: String,
    pub variants: bool,
    pub total: u64,
    pub days: Vec<DayCount>,
}
