use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};

use crate::dtos::{CharacterResponse, CreateCharacterRequest, UpdateCharacterRequest};
use crate::queries::{CharacterFilter, CharacterQuery};
use crate::traits::CharacterRepository;
use crate::validation::{validate_alias, validate_pagination, validate_real_name};

#[derive(Clone)]
pub struct CharacterService {
    repo: Arc<dyn CharacterRepository>,
}

impl CharacterService {
    pub fn new(repo: Arc<dyn CharacterRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_by_id(&self, id: &Id) -> AppResult<CharacterResponse> {
        let character = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("character with id {} not found", id)))?;

        let powers = self
            .repo
            .find_powers_for_character(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        let appearances_count = self
            .repo
            .count_appearances(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let affiliation = if let Some(affiliation_id) = &character.affiliation_id {
            self.repo
                .find_team_summary(affiliation_id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?
        } else {
            None
        };

        Ok(CharacterResponse {
            id: character.id,
            alias: character.alias.as_str().to_string(),
            real_name: character.real_name.as_str().to_string(),
            description: character.description,
            alignment: character.alignment,
            status: character.status,
            affiliation,
            powers: powers.into_iter().map(|p| p.into()).collect(),
            appearances_count,
            image_url: character.image_url.clone(),
            created_at: character.timestamps.created_at,
            updated_at: character.timestamps.updated_at,
        })
    }

    pub async fn list(
        &self,
        page: u64,
        limit: u64,
        filter: &CharacterFilter,
    ) -> AppResult<Paginated<CharacterResponse>> {
        let (page, limit) = validate_pagination(page, limit)?;
        let query = CharacterQuery::new(page, limit).with_filter(filter.clone());
        let paginated = self
            .repo
            .search(&query)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let mut responses = Vec::with_capacity(paginated.data.len());
        for character in paginated.data {
            let id = character.id;
            let powers = self
                .repo
                .find_powers_for_character(&id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            let appearances_count = self
                .repo
                .count_appearances(&id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            let affiliation = if let Some(aff_id) = &character.affiliation_id {
                self.repo
                    .find_team_summary(aff_id)
                    .await
                    .map_err(|e| AppError::database(e.to_string()))?
            } else {
                None
            };

            responses.push(CharacterResponse {
                id: character.id,
                alias: character.alias.as_str().to_string(),
                real_name: character.real_name.as_str().to_string(),
                description: character.description,
                alignment: character.alignment,
                status: character.status,
                affiliation,
                powers: powers.into_iter().map(|p| p.into()).collect(),
                appearances_count,
                image_url: character.image_url.clone(),
                created_at: character.timestamps.created_at,
                updated_at: character.timestamps.updated_at,
            });
        }

        Ok(Paginated::new(responses, page, limit, paginated.total))
    }

    pub async fn create(&self, req: &CreateCharacterRequest) -> AppResult<CharacterResponse> {
        validate_alias(&req.alias)?;
        validate_real_name(&req.real_name)?;

        let alias =
            marvel_domain::value_objects::Alias::new(&req.alias).map_err(AppError::validation)?;
        let real_name = marvel_domain::value_objects::RealName::new(&req.real_name)
            .map_err(AppError::validation)?;

        let character = marvel_domain::Character::new(
            alias,
            real_name,
            req.description.clone(),
            req.alignment,
            req.status,
            req.affiliation_id,
        );

        let saved = self
            .repo
            .save(&character)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        for power_id in &req.power_ids {
            self.repo
                .assign_power(&saved.id, power_id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
        }

        self.get_by_id(&saved.id).await
    }

    pub async fn update(
        &self,
        id: &Id,
        req: &UpdateCharacterRequest,
    ) -> AppResult<CharacterResponse> {
        validate_alias(&req.alias)?;
        validate_real_name(&req.real_name)?;

        let mut character = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("character with id {} not found", id)))?;

        character.alias =
            marvel_domain::value_objects::Alias::new(&req.alias).map_err(AppError::validation)?;
        character.real_name = marvel_domain::value_objects::RealName::new(&req.real_name)
            .map_err(AppError::validation)?;
        character.description = req.description.clone();
        character.alignment = req.alignment;
        character.status = req.status;
        character.affiliation_id = req.affiliation_id;
        character.timestamps.touch();

        self.repo
            .save(&character)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.repo
            .replace_powers(id, &req.power_ids)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.get_by_id(id).await
    }

    pub async fn delete(&self, id: &Id) -> AppResult<()> {
        self.repo
            .delete(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(())
    }
}
