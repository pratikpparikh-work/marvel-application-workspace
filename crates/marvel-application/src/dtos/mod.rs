mod release;

pub use release::*;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use marvel_core::Id;
use marvel_domain::enums::{MediaType, PowerCategory, Role, Status};
use marvel_domain::{Alignment, Character, Favorite, Power, RosterCharacter, Team, User};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCharacterRequest {
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: Alignment,
    pub status: Status,
    pub affiliation_id: Option<Id>,
    pub power_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCharacterRequest {
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: Alignment,
    pub status: Status,
    pub affiliation_id: Option<Id>,
    pub power_ids: Vec<Id>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterResponse {
    pub id: Id,
    pub alias: String,
    pub real_name: String,
    pub description: Option<String>,
    pub alignment: Alignment,
    pub status: Status,
    pub affiliation: Option<TeamSummary>,
    pub powers: Vec<PowerSummary>,
    pub appearances_count: usize,
    pub image_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSummary {
    pub id: Id,
    pub alias: String,
    pub real_name: String,
    pub alignment: Alignment,
    pub status: Status,
    pub image_url: Option<String>,
}

impl From<Character> for CharacterSummary {
    fn from(c: Character) -> Self {
        Self {
            id: c.id,
            alias: c.alias.as_str().to_string(),
            real_name: c.real_name.as_str().to_string(),
            alignment: c.alignment,
            status: c.status,
            image_url: c.image_url,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamSummary {
    pub id: Id,
    pub name: String,
}

impl From<Team> for TeamSummary {
    fn from(t: Team) -> Self {
        Self {
            id: t.id,
            name: t.name,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerSummary {
    pub id: Id,
    pub name: String,
    pub category: PowerCategory,
}

impl From<Power> for PowerSummary {
    fn from(p: Power) -> Self {
        Self {
            id: p.id,
            name: p.name,
            category: p.category,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTeamRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTeamRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamResponse {
    pub id: Id,
    pub name: String,
    pub description: Option<String>,
    pub characters_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePowerRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: PowerCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePowerRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: PowerCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerResponse {
    pub id: Id,
    pub name: String,
    pub description: Option<String>,
    pub category: PowerCategory,
    pub characters_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAppearanceRequest {
    pub title: String,
    pub media_type: MediaType,
    pub release_date: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAppearanceRequest {
    pub title: String,
    pub media_type: MediaType,
    pub release_date: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceResponse {
    pub id: Id,
    pub character_id: Id,
    pub title: String,
    pub media_type: MediaType,
    pub release_date: Option<chrono::NaiveDate>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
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
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshResponse {
    pub access_token: String,
    pub expires_in: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSummary {
    pub id: Id,
    pub email: String,
    pub role: Role,
}

impl From<User> for UserSummary {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            email: u.email.as_str().to_string(),
            role: u.role,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub id: Id,
    pub email: String,
    pub role: Role,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateFavoriteRequest {
    pub character_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FavoriteResponse {
    pub user_id: Id,
    pub character_id: Id,
    pub character: Option<CharacterSummary>,
    pub created_at: DateTime<Utc>,
}

impl From<Favorite> for FavoriteResponse {
    fn from(f: Favorite) -> Self {
        Self {
            user_id: f.user_id,
            character_id: f.character_id,
            character: None,
            created_at: f.created_at.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRosterRequest {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRosterRequest {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RosterResponse {
    pub id: Id,
    pub user_id: Id,
    pub name: String,
    pub characters: Vec<CharacterSummary>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddRosterCharacterRequest {
    pub character_id: Id,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteResponse {
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BooleanResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RosterCharacterResponse {
    pub roster_id: Id,
    pub character_id: Id,
}

impl From<RosterCharacter> for RosterCharacterResponse {
    fn from(rc: RosterCharacter) -> Self {
        Self {
            roster_id: rc.roster_id,
            character_id: rc.character_id,
        }
    }
}

pub mod prelude {
    pub use super::{
        AddRosterCharacterRequest, AppearanceResponse, BooleanResponse, CharacterResponse,
        CharacterSummary, CreateAppearanceRequest, CreateCharacterRequest, CreateFavoriteRequest,
        CreatePowerRequest, CreateRosterRequest, CreateTeamRequest, DeleteResponse,
        FavoriteResponse, LoginRequest, LoginResponse, PowerResponse, PowerSummary, RefreshRequest,
        RefreshResponse, RegisterRequest, RegisterResponse, RosterCharacterResponse,
        RosterResponse, TeamResponse, TeamSummary, UpdateAppearanceRequest, UpdateCharacterRequest,
        UpdatePowerRequest, UpdateRosterRequest, UpdateTeamRequest, UserSummary,
    };
}
