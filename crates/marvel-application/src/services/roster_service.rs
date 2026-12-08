use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};

use crate::dtos::{
    AddRosterCharacterRequest, CharacterSummary, CreateRosterRequest, RosterResponse,
    UpdateRosterRequest,
};
use crate::traits::{CharacterRepository, RosterRepository};
use crate::validation::{validate_pagination, validate_roster_name};

#[derive(Clone)]
pub struct RosterService {
    roster_repo: Arc<dyn RosterRepository>,
    character_repo: Arc<dyn CharacterRepository>,
}

impl RosterService {
    pub fn new(
        roster_repo: Arc<dyn RosterRepository>,
        character_repo: Arc<dyn CharacterRepository>,
    ) -> Self {
        Self {
            roster_repo,
            character_repo,
        }
    }

    pub async fn get_by_id(&self, id: &Id) -> AppResult<RosterResponse> {
        let roster = self
            .roster_repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("roster with id {} not found", id)))?;

        let characters = self
            .roster_repo
            .find_characters(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        let character_summaries: Vec<CharacterSummary> =
            characters.into_iter().map(CharacterSummary::from).collect();

        Ok(RosterResponse {
            id: roster.id,
            user_id: roster.user_id,
            name: roster.name,
            characters: character_summaries,
            created_at: roster.timestamps.created_at,
            updated_at: roster.timestamps.updated_at,
        })
    }

    pub async fn list_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> AppResult<Paginated<RosterResponse>> {
        let (page, limit) = validate_pagination(page, limit)?;
        let paginated = self
            .roster_repo
            .find_by_user(user_id, page, limit)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let mut responses = Vec::with_capacity(paginated.data.len());
        for roster in paginated.data {
            let characters = self
                .roster_repo
                .find_characters(&roster.id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            let character_summaries: Vec<CharacterSummary> =
                characters.into_iter().map(CharacterSummary::from).collect();

            responses.push(RosterResponse {
                id: roster.id,
                user_id: roster.user_id,
                name: roster.name,
                characters: character_summaries,
                created_at: roster.timestamps.created_at,
                updated_at: roster.timestamps.updated_at,
            });
        }

        Ok(Paginated::new(responses, page, limit, paginated.total))
    }

    pub async fn create(
        &self,
        user_id: &Id,
        req: &CreateRosterRequest,
    ) -> AppResult<RosterResponse> {
        validate_roster_name(&req.name)?;

        let roster = marvel_domain::CustomRoster::new(*user_id, req.name.clone());
        let saved = self
            .roster_repo
            .save(&roster)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.get_by_id(&saved.id).await
    }

    pub async fn update(&self, id: &Id, req: &UpdateRosterRequest) -> AppResult<RosterResponse> {
        validate_roster_name(&req.name)?;

        let mut roster = self
            .roster_repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("roster with id {} not found", id)))?;

        roster.update_name(req.name.clone());

        self.roster_repo
            .save(&roster)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.get_by_id(id).await
    }

    pub async fn delete(&self, id: &Id) -> AppResult<()> {
        self.roster_repo
            .delete(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(())
    }

    pub async fn add_character(
        &self,
        roster_id: &Id,
        req: &AddRosterCharacterRequest,
    ) -> AppResult<()> {
        if self
            .character_repo
            .find_by_id(&req.character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .is_none()
        {
            return Err(AppError::not_found(format!(
                "character with id {} not found",
                req.character_id
            )));
        }

        self.roster_repo
            .add_character(roster_id, &req.character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(())
    }

    pub async fn remove_character(&self, roster_id: &Id, character_id: &Id) -> AppResult<()> {
        self.roster_repo
            .remove_character(roster_id, character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(())
    }
}
