use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};

use crate::dtos::{CreatePowerRequest, PowerResponse, UpdatePowerRequest};
use crate::traits::PowerRepository;
use crate::validation::{validate_pagination, validate_power_name};

#[derive(Clone)]
pub struct PowerService {
    repo: Arc<dyn PowerRepository>,
}

impl PowerService {
    pub fn new(repo: Arc<dyn PowerRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_by_id(&self, id: &Id) -> AppResult<PowerResponse> {
        let power = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("power with id {} not found", id)))?;

        let characters_count = self
            .repo
            .count_characters(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(PowerResponse {
            id: power.id,
            name: power.name,
            description: power.description,
            category: power.category,
            characters_count,
            created_at: power.timestamps.created_at,
            updated_at: power.timestamps.updated_at,
        })
    }

    pub async fn list(
        &self,
        page: u64,
        limit: u64,
        category: Option<&str>,
    ) -> AppResult<Paginated<PowerResponse>> {
        let (page, limit) = validate_pagination(page, limit)?;

        let paginated = if let Some(cat) = category {
            self.repo
                .find_by_category(cat, page, limit)
                .await
                .map_err(|e| AppError::database(e.to_string()))?
        } else {
            self.repo
                .find_all(page, limit)
                .await
                .map_err(|e| AppError::database(e.to_string()))?
        };

        let mut responses = Vec::with_capacity(paginated.data.len());
        for power in paginated.data {
            let characters_count = self
                .repo
                .count_characters(&power.id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            responses.push(PowerResponse {
                id: power.id,
                name: power.name,
                description: power.description,
                category: power.category,
                characters_count,
                created_at: power.timestamps.created_at,
                updated_at: power.timestamps.updated_at,
            });
        }

        Ok(Paginated::new(responses, page, limit, paginated.total))
    }

    pub async fn create(&self, req: &CreatePowerRequest) -> AppResult<PowerResponse> {
        validate_power_name(&req.name)?;

        let power =
            marvel_domain::Power::new(req.name.clone(), req.description.clone(), req.category);
        let saved = self
            .repo
            .save(&power)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        self.get_by_id(&saved.id).await
    }

    pub async fn update(&self, id: &Id, req: &UpdatePowerRequest) -> AppResult<PowerResponse> {
        validate_power_name(&req.name)?;

        let mut power = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("power with id {} not found", id)))?;

        power.update_name(req.name.clone());
        power.update_description(req.description.clone());
        power.update_category(req.category);

        self.repo
            .save(&power)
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

    pub async fn find_by_character(&self, character_id: &Id) -> AppResult<Vec<PowerResponse>> {
        let powers = self
            .repo
            .find_by_character(character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let mut responses = Vec::with_capacity(powers.len());
        for power in powers {
            let characters_count = self
                .repo
                .count_characters(&power.id)
                .await
                .map_err(|e| AppError::database(e.to_string()))?;
            responses.push(PowerResponse {
                id: power.id,
                name: power.name,
                description: power.description,
                category: power.category,
                characters_count,
                created_at: power.timestamps.created_at,
                updated_at: power.timestamps.updated_at,
            });
        }

        Ok(responses)
    }
}
