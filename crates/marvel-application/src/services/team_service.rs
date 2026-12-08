use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};

use crate::dtos::{CreateTeamRequest, TeamResponse, UpdateTeamRequest};
use crate::queries::TeamQuery;
use crate::traits::TeamRepository;
use crate::validation::{validate_pagination, validate_team_name};

#[derive(Clone)]
pub struct TeamService {
    repo: Arc<dyn TeamRepository>,
}

impl TeamService {
    pub fn new(repo: Arc<dyn TeamRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_by_id(&self, id: &Id) -> AppResult<TeamResponse> {
        let team = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("team with id {} not found", id)))?;

        let characters_count = self
            .repo
            .count_characters(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(TeamResponse {
            id: team.id,
            name: team.name,
            description: team.description,
            characters_count,
            created_at: team.timestamps.created_at,
            updated_at: team.timestamps.updated_at,
        })
    }

    pub async fn list(
        &self,
        page: u64,
        limit: u64,
        search: Option<&str>,
    ) -> AppResult<Paginated<TeamResponse>> {
        let (page, limit) = validate_pagination(page, limit)?;
        let _query = TeamQuery {
            page,
            limit,
            search: search.map(|s| s.to_string()),
        };
        let paginated = self
            .repo
            .find_all(page, limit)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let mut responses = Vec::with_capacity(paginated.data.len());
        for team in paginated.data {
            let characters_count = self
                .repo
                .count_characters(&team.id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            responses.push(TeamResponse {
                id: team.id,
                name: team.name,
                description: team.description,
                characters_count,
                created_at: team.timestamps.created_at,
                updated_at: team.timestamps.updated_at,
            });
        }

        Ok(Paginated::new(responses, page, limit, paginated.total))
    }

    pub async fn create(&self, req: &CreateTeamRequest) -> AppResult<TeamResponse> {
        validate_team_name(&req.name)?;

        if self
            .repo
            .find_by_name(&req.name)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .is_some()
        {
            return Err(AppError::conflict("team name already exists"));
        }

        let team = marvel_domain::Team::new(req.name.clone(), req.description.clone());
        let saved = self
            .repo
            .save(&team)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.get_by_id(&saved.id).await
    }

    pub async fn update(&self, id: &Id, req: &UpdateTeamRequest) -> AppResult<TeamResponse> {
        validate_team_name(&req.name)?;

        let existing = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("team with id {} not found", id)))?;

        if existing.name != req.name
            && self
                .repo
                .find_by_name(&req.name)
                .await
                .map_err(|e| AppError::database(e.to_string()))?
                .is_some()
        {
            return Err(AppError::conflict("team name already exists"));
        }

        let mut team = existing;
        team.update_name(req.name.clone());
        team.update_description(req.description.clone());

        self.repo
            .save(&team)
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
