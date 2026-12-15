use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id};
use marvel_domain::enums::{MediaType, PowerCategory};
use marvel_domain::value_objects::{Alias, RealName};
use marvel_domain::{Appearance, Character, Power, Status};

use crate::dtos::{CharacterResponse, CharacterSyncResponse};
use crate::external::{
    parse_alignment, parse_first_appearance_year, ExternalApiClient, PowerStats, SuperheroCharacter,
};
use crate::services::ReleaseSyncService;
use crate::traits::{AppearanceRepository, CharacterRepository, PowerRepository};

#[derive(Clone)]
pub struct SyncService {
    character_repo: Arc<dyn CharacterRepository>,
    power_repo: Arc<dyn PowerRepository>,
    appearance_repo: Arc<dyn AppearanceRepository>,
    api_client: Arc<dyn ExternalApiClient>,
    release_sync: Option<ReleaseSyncService>,
}

impl SyncService {
    pub fn new(
        character_repo: Arc<dyn CharacterRepository>,
        power_repo: Arc<dyn PowerRepository>,
        appearance_repo: Arc<dyn AppearanceRepository>,
        api_client: Arc<dyn ExternalApiClient>,
    ) -> Self {
        Self {
            character_repo,
            power_repo,
            appearance_repo,
            api_client,
            release_sync: None,
        }
    }

    pub fn with_release_sync(mut self, release_sync: ReleaseSyncService) -> Self {
        self.release_sync = Some(release_sync);
        self
    }

    pub async fn sync_character(
        &self,
        api_character: &SuperheroCharacter,
    ) -> AppResult<CharacterResponse> {
        let character = self.save_character(api_character).await?;
        self.build_character_response(&character.id).await
    }

    pub async fn sync_character_with_releases(
        &self,
        api_character: &SuperheroCharacter,
        skip_releases: bool,
    ) -> AppResult<CharacterSyncResponse> {
        let character = self.save_character(api_character).await?;
        let releases = match (&self.release_sync, skip_releases) {
            (Some(release_sync), false) => Some(release_sync.sync_for_character(&character).await),
            _ => None,
        };
        let response = self.build_character_response(&character.id).await?;
        Ok(CharacterSyncResponse {
            character: response,
            releases,
        })
    }

    async fn save_character(&self, api_character: &SuperheroCharacter) -> AppResult<Character> {
        let alignment = parse_alignment(&api_character.biography.alignment);
        let alias = Alias::new(&api_character.name).map_err(AppError::validation)?;
        let real_name =
            RealName::new(&api_character.biography.full_name).map_err(AppError::validation)?;

        let description = self.build_description(api_character);
        let image_url = Some(api_character.image.url.trim().to_string()).filter(|u| !u.is_empty());
        let external_id = api_character.id.trim().to_string();

        let existing = self
            .character_repo
            .find_by_external_id(&external_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        if let Some(mut character) = existing {
            character.alias = alias;
            character.real_name = real_name;
            character.add_description(Some(description));
            character.update_alignment(alignment);
            character.update_image(image_url);
            let saved = self
                .character_repo
                .save(&character)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            return Ok(saved);
        }

        let character = Character::new(
            alias,
            real_name,
            Some(description),
            alignment,
            Status::Active,
            None,
        )
        .with_media(image_url, Some(external_id));

        let saved = self
            .character_repo
            .save(&character)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let power_ids = self
            .create_powers(&api_character.powerstats, &saved.id)
            .await?;

        for power_id in &power_ids {
            self.character_repo
                .assign_power(&saved.id, power_id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
        }

        self.create_appearance(api_character, &saved.id).await?;

        Ok(saved)
    }

    pub async fn sync_character_by_id(
        &self,
        api_id: &str,
        skip_releases: bool,
    ) -> AppResult<CharacterSyncResponse> {
        let api_character = self.api_client.fetch_character(api_id).await?;
        self.sync_character_with_releases(&api_character, skip_releases)
            .await
    }

    pub async fn search_and_sync(
        &self,
        query: &str,
        skip_releases: bool,
    ) -> AppResult<Vec<CharacterSyncResponse>> {
        let characters = self.api_client.search_characters(query).await?;

        let mut results = Vec::new();
        for character in &characters {
            match self
                .sync_character_with_releases(character, skip_releases)
                .await
            {
                Ok(response) => results.push(response),
                Err(e) => {
                    tracing::warn!("Failed to sync character {}: {}", character.name, e);
                }
            }
        }
        Ok(results)
    }

    fn build_description(&self, api_character: &SuperheroCharacter) -> String {
        let mut parts = Vec::new();

        parts.push(format!("Publisher: {}", api_character.biography.publisher));
        if !api_character.biography.place_of_birth.is_empty()
            && api_character.biography.place_of_birth != "-"
        {
            parts.push(format!(
                "Place of Birth: {}",
                api_character.biography.place_of_birth
            ));
        }
        if !api_character.biography.first_appearance.is_empty()
            && api_character.biography.first_appearance != "-"
        {
            parts.push(format!(
                "First Appearance: {}",
                api_character.biography.first_appearance
            ));
        }
        if !api_character.appearance.gender.is_empty() && api_character.appearance.gender != "-" {
            parts.push(format!("Gender: {}", api_character.appearance.gender));
        }
        if !api_character.appearance.race.is_empty() && api_character.appearance.race != "-" {
            parts.push(format!("Race: {}", api_character.appearance.race));
        }
        if !api_character.work.occupation.is_empty() && api_character.work.occupation != "-" {
            parts.push(format!("Occupation: {}", api_character.work.occupation));
        }
        if !api_character.connections.group_affiliation.is_empty()
            && api_character.connections.group_affiliation != "-"
        {
            parts.push(format!(
                "Group Affiliation: {}",
                api_character.connections.group_affiliation
            ));
        }
        if !api_character.connections.relatives.is_empty()
            && api_character.connections.relatives != "-"
        {
            parts.push(format!(
                "Relatives: {}",
                api_character.connections.relatives
            ));
        }

        parts.join(" | ")
    }

    async fn create_powers(
        &self,
        powerstats: &PowerStats,
        character_id: &Id,
    ) -> AppResult<Vec<Id>> {
        let _ = character_id;
        let mut power_ids = Vec::new();

        let stats: Vec<(&str, &Option<String>, PowerCategory)> = vec![
            ("Strength", &powerstats.strength, PowerCategory::Physical),
            ("Speed", &powerstats.speed, PowerCategory::Physical),
            (
                "Durability",
                &powerstats.durability,
                PowerCategory::Physical,
            ),
            (
                "Intelligence",
                &powerstats.intelligence,
                PowerCategory::Mental,
            ),
            ("Combat", &powerstats.combat, PowerCategory::Physical),
            ("Power", &powerstats.power, PowerCategory::Energy),
        ];

        for (name, value, category) in stats {
            if let Some(val) = value {
                if val.is_empty() || val == "-" {
                    continue;
                }
                let power = Power::new(
                    name.to_string(),
                    Some(format!("Stat value: {}", val)),
                    category,
                );
                let saved = self
                    .power_repo
                    .save(&power)
                    .await
                    .map_err(|e| AppError::database(e.to_string()))?;
                power_ids.push(saved.id);
            }
        }

        Ok(power_ids)
    }

    async fn create_appearance(
        &self,
        api_character: &SuperheroCharacter,
        character_id: &Id,
    ) -> AppResult<()> {
        let title = api_character.biography.publisher.clone();
        let release_date = parse_first_appearance_year(&api_character.biography.first_appearance);

        let appearance = Appearance::new(*character_id, title, MediaType::Comic, release_date);

        self.appearance_repo
            .save(&appearance)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(())
    }

    async fn build_character_response(&self, character_id: &Id) -> AppResult<CharacterResponse> {
        let character = self
            .character_repo
            .find_by_id(character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| {
                AppError::not_found(format!("character with id {} not found", character_id))
            })?;

        let powers = self
            .character_repo
            .find_powers_for_character(character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        let appearances_count = self
            .character_repo
            .count_appearances(character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(CharacterResponse {
            id: character.id,
            alias: character.alias.as_str().to_string(),
            real_name: character.real_name.as_str().to_string(),
            description: character.description,
            alignment: character.alignment,
            status: character.status,
            affiliation: None,
            powers: powers.into_iter().map(|p| p.into()).collect(),
            appearances_count,
            image_url: character.image_url.clone(),
            created_at: character.timestamps.created_at,
            updated_at: character.timestamps.updated_at,
        })
    }
}
