use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, values};

use marvel_application::{FavoriteRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::Favorite;

use crate::persistence::models::{FavoriteModel, from_chrono, to_chrono};
use crate::persistence::postgres::Database;

pub struct PostgresFavoriteRepository {
    _pool: Arc<Database>,
}

impl PostgresFavoriteRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_favorite(model: &FavoriteModel) -> Favorite {
        Favorite::with_created_at(
            Id::from_uuid(model.user_id),
            Id::from_uuid(model.character_id),
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.created_at),
            },
        )
    }
}

#[async_trait]
impl FavoriteRepository for PostgresFavoriteRepository {
    async fn find_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Favorite>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<FavoriteModel> = conn
            .table("favorites")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("favorites")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Favorite> = rows.iter().map(Self::model_to_favorite).collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn find_by_user_and_character(
        &self,
        user_id: &Id,
        character_id: &Id,
    ) -> Result<Option<Favorite>, RepositoryError> {
        let row: Option<FavoriteModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("favorites")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .filter(col("character_id").eq(character_id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_favorite(&r))),
            None => Ok(None),
        }
    }

    async fn save(&self, favorite: &Favorite) -> Result<Favorite, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("favorites")
            .insert_or_ignore(values! {
                user_id: favorite.user_id.as_uuid(),
                character_id: favorite.character_id.as_uuid(),
                created_at: from_chrono(favorite.created_at.created_at),
            })
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: FavoriteModel = conn
            .table("favorites")
            .filter(col("user_id").eq(favorite.user_id.as_uuid()))
            .filter(col("character_id").eq(favorite.character_id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved favorite".to_string())
            })?;

        Ok(Self::model_to_favorite(&row))
    }

    async fn delete(&self, user_id: &Id, character_id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("favorites")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .filter(col("character_id").eq(character_id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn delete_by_user(&self, user_id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("favorites")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
