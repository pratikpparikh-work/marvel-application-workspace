use async_trait::async_trait;

use marvel_core::{Id, Paginated};
use marvel_domain::{
    Appearance, Character, CustomRoster, Favorite, Power, RosterCharacter, Team, User,
};

use crate::dtos::{CharacterSummary, TeamSummary};
use crate::queries::CharacterQuery;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("database: {0}")]
    Database(String),
    #[error("serialization: {0}")]
    Serialization(String),
}

#[async_trait]
pub trait CharacterRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Character>, RepositoryError>;
    async fn find_by_external_id(
        &self,
        external_id: &str,
    ) -> Result<Option<Character>, RepositoryError>;
    async fn find_all(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError>;
    async fn search(&self, query: &CharacterQuery)
        -> Result<Paginated<Character>, RepositoryError>;
    async fn find_by_team(
        &self,
        team_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError>;
    async fn find_by_power(
        &self,
        power_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError>;
    async fn save(&self, character: &Character) -> Result<Character, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
    async fn count_powers(&self, character_id: &Id) -> Result<usize, RepositoryError>;
    async fn count_appearances(&self, character_id: &Id) -> Result<usize, RepositoryError>;
    async fn find_powers_for_character(
        &self,
        character_id: &Id,
    ) -> Result<Vec<Power>, RepositoryError>;
    async fn find_summaries(&self, ids: &[Id]) -> Result<Vec<CharacterSummary>, RepositoryError>;
    async fn find_team_summary(&self, team_id: &Id)
        -> Result<Option<TeamSummary>, RepositoryError>;
    async fn assign_power(&self, character_id: &Id, power_id: &Id) -> Result<(), RepositoryError>;
    async fn unassign_power(&self, character_id: &Id, power_id: &Id)
        -> Result<(), RepositoryError>;
    async fn replace_powers(
        &self,
        character_id: &Id,
        power_ids: &[Id],
    ) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait TeamRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Team>, RepositoryError>;
    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Team>, RepositoryError>;
    async fn find_by_name(&self, name: &str) -> Result<Option<Team>, RepositoryError>;
    async fn save(&self, team: &Team) -> Result<Team, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
    async fn count_characters(&self, team_id: &Id) -> Result<usize, RepositoryError>;
    async fn find_characters(&self, team_id: &Id) -> Result<Vec<Character>, RepositoryError>;
}

#[async_trait]
pub trait PowerRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Power>, RepositoryError>;
    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Power>, RepositoryError>;
    async fn find_by_category(
        &self,
        category: &str,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Power>, RepositoryError>;
    async fn save(&self, power: &Power) -> Result<Power, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
    async fn count_characters(&self, power_id: &Id) -> Result<usize, RepositoryError>;
    async fn assign_to_character(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError>;
    async fn unassign_from_character(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError>;
    async fn find_by_character(&self, character_id: &Id) -> Result<Vec<Power>, RepositoryError>;
}

#[async_trait]
pub trait AppearanceRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Appearance>, RepositoryError>;
    async fn find_by_character(
        &self,
        character_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Appearance>, RepositoryError>;
    async fn save(&self, appearance: &Appearance) -> Result<Appearance, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<User>, RepositoryError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError>;
    async fn save(&self, user: &User) -> Result<User, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait FavoriteRepository: Send + Sync {
    async fn find_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Favorite>, RepositoryError>;
    async fn find_by_user_and_character(
        &self,
        user_id: &Id,
        character_id: &Id,
    ) -> Result<Option<Favorite>, RepositoryError>;
    async fn save(&self, favorite: &Favorite) -> Result<Favorite, RepositoryError>;
    async fn delete(&self, user_id: &Id, character_id: &Id) -> Result<(), RepositoryError>;
    async fn delete_by_user(&self, user_id: &Id) -> Result<(), RepositoryError>;
}

#[async_trait]
pub trait RosterRepository: Send + Sync {
    async fn find_by_id(&self, id: &Id) -> Result<Option<CustomRoster>, RepositoryError>;
    async fn find_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<CustomRoster>, RepositoryError>;
    async fn save(&self, roster: &CustomRoster) -> Result<CustomRoster, RepositoryError>;
    async fn delete(&self, id: &Id) -> Result<(), RepositoryError>;
    async fn add_character(&self, roster_id: &Id, character_id: &Id)
        -> Result<(), RepositoryError>;
    async fn remove_character(
        &self,
        roster_id: &Id,
        character_id: &Id,
    ) -> Result<(), RepositoryError>;
    async fn find_characters(&self, roster_id: &Id) -> Result<Vec<Character>, RepositoryError>;
    async fn find_roster_characters(
        &self,
        roster_id: &Id,
    ) -> Result<Vec<RosterCharacter>, RepositoryError>;
}

#[async_trait]
pub trait RevokedTokenRepository: Send + Sync {
    async fn revoke(&self, token: &str, expires_at: i64) -> Result<(), RepositoryError>;
    async fn is_revoked(&self, token: &str) -> Result<bool, RepositoryError>;
}
