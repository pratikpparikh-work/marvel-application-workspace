use std::sync::Arc;

use marvel_core::{AppError, AppResult, Id, Paginated};
use marvel_domain::Favorite;

use crate::dtos::CharacterSummary;
use crate::traits::{CharacterRepository, FavoriteRepository};

#[derive(Clone)]
pub struct FavoriteService {
    favorite_repo: Arc<dyn FavoriteRepository>,
    character_repo: Arc<dyn CharacterRepository>,
}

impl FavoriteService {
    pub fn new(
        favorite_repo: Arc<dyn FavoriteRepository>,
        character_repo: Arc<dyn CharacterRepository>,
    ) -> Self {
        Self {
            favorite_repo,
            character_repo,
        }
    }

    pub async fn list_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> AppResult<Paginated<CharacterSummary>> {
        let favorites = self
            .favorite_repo
            .find_by_user(user_id, page, limit)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let character_ids: Vec<Id> = favorites.data.iter().map(|f| f.character_id).collect();
        let characters = self
            .character_repo
            .find_summaries(&character_ids)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;

        let total = characters.len() as u64;
        Ok(Paginated::new(characters, page, limit, total))
    }

    pub async fn add(&self, user_id: &Id, character_id: &Id) -> AppResult<Favorite> {
        if self
            .character_repo
            .find_by_id(character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?
            .is_none()
        {
            return Err(AppError::not_found(format!(
                "character with id {} not found",
                character_id
            )));
        }

        let favorite = marvel_domain::Favorite::new(*user_id, *character_id);
        self.favorite_repo
            .save(&favorite)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(favorite)
    }

    pub async fn remove(&self, user_id: &Id, character_id: &Id) -> AppResult<()> {
        self.favorite_repo
            .delete(user_id, character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(())
    }

    pub async fn is_favorite(&self, user_id: &Id, character_id: &Id) -> AppResult<bool> {
        let favorite = self
            .favorite_repo
            .find_by_user_and_character(user_id, character_id)
            .await
            .map_err(|e| AppError::database(e.to_string()))?;
        Ok(favorite.is_some())
    }
}
