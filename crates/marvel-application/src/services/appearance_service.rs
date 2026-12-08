use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};

use crate::dtos::{AppearanceResponse, CreateAppearanceRequest, UpdateAppearanceRequest};
use crate::traits::AppearanceRepository;

#[derive(Clone)]
pub struct AppearanceService {
    repo: Arc<dyn AppearanceRepository>,
}

impl AppearanceService {
    pub fn new(repo: Arc<dyn AppearanceRepository>) -> Self {
        Self { repo }
    }

    pub async fn get_by_id(&self, id: &Id) -> AppResult<AppearanceResponse> {
        let appearance = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("appearance with id {} not found", id)))?;

        Ok(AppearanceResponse {
            id: appearance.id,
            character_id: appearance.character_id,
            title: appearance.title,
            media_type: appearance.media_type,
            release_date: appearance.release_date,
            created_at: appearance.created_at.created_at,
        })
    }

    pub async fn list_by_character(
        &self,
        character_id: &Id,
        page: u64,
        limit: u64,
    ) -> AppResult<Paginated<AppearanceResponse>> {
        let paginated = self
            .repo
            .find_by_character(character_id, page, limit)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let responses: Vec<AppearanceResponse> = paginated
            .data
            .into_iter()
            .map(|a| AppearanceResponse {
                id: a.id,
                character_id: a.character_id,
                title: a.title,
                media_type: a.media_type,
                release_date: a.release_date,
                created_at: a.created_at.created_at,
            })
            .collect();

        Ok(Paginated::new(
            responses,
            paginated.page,
            paginated.limit,
            paginated.total,
        ))
    }

    pub async fn create(
        &self,
        character_id: &Id,
        req: &CreateAppearanceRequest,
    ) -> AppResult<AppearanceResponse> {
        let appearance = marvel_domain::Appearance::new(
            *character_id,
            req.title.clone(),
            req.media_type,
            req.release_date,
        );
        let saved = self
            .repo
            .save(&appearance)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        Ok(AppearanceResponse {
            id: saved.id,
            character_id: saved.character_id,
            title: saved.title,
            media_type: saved.media_type,
            release_date: saved.release_date,
            created_at: saved.created_at.created_at,
        })
    }

    pub async fn update(
        &self,
        id: &Id,
        req: &UpdateAppearanceRequest,
    ) -> AppResult<AppearanceResponse> {
        let mut appearance = self
            .repo
            .find_by_id(id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .ok_or_else(|| AppError::not_found(format!("appearance with id {} not found", id)))?;

        appearance.update_title(req.title.clone());
        appearance.update_media_type(req.media_type);
        appearance.update_release_date(req.release_date);

        self.repo
            .save(&appearance)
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
