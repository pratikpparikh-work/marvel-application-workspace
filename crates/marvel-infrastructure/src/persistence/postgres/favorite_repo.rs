use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{FavoriteRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::Favorite;

use crate::persistence::postgres::Database;

pub struct PostgresFavoriteRepository {
    pool: Arc<Database>,
}

impl PostgresFavoriteRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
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
        let rows = sqlx::query(
            r#"
            SELECT user_id, character_id, created_at
            FROM favorites
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id.as_uuid())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM favorites WHERE user_id = $1")
            .bind(user_id.as_uuid())
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Favorite> = rows
            .iter()
            .filter_map(|r| {
                let user_id: uuid::Uuid = r.try_get("user_id").ok()?;
                let character_id: uuid::Uuid = r.try_get("character_id").ok()?;
                let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").ok()?;
                Some(Favorite::with_created_at(
                    Id::from_uuid(user_id),
                    Id::from_uuid(character_id),
                    marvel_core::Timestamp {
                        created_at,
                        updated_at: created_at,
                    },
                ))
            })
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn find_by_user_and_character(
        &self,
        user_id: &Id,
        character_id: &Id,
    ) -> Result<Option<Favorite>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT user_id, character_id, created_at
            FROM favorites
            WHERE user_id = $1 AND character_id = $2
            "#,
        )
        .bind(user_id.as_uuid())
        .bind(character_id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let uid: uuid::Uuid = r
                    .try_get("user_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let cid: uuid::Uuid = r
                    .try_get("character_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let created_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("created_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Some(Favorite::with_created_at(
                    Id::from_uuid(uid),
                    Id::from_uuid(cid),
                    marvel_core::Timestamp {
                        created_at,
                        updated_at: created_at,
                    },
                )))
            }
            None => Ok(None),
        }
    }

    async fn save(&self, favorite: &Favorite) -> Result<Favorite, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO favorites (user_id, character_id, created_at)
            VALUES ($1, $2, $3)
            ON CONFLICT DO NOTHING
            RETURNING user_id, character_id, created_at
            "#,
        )
        .bind(favorite.user_id.as_uuid())
        .bind(favorite.character_id.as_uuid())
        .bind(favorite.created_at.created_at)
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match saved {
            Some(r) => {
                let uid: uuid::Uuid = r
                    .try_get("user_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let cid: uuid::Uuid = r
                    .try_get("character_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let created_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("created_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Favorite::with_created_at(
                    Id::from_uuid(uid),
                    Id::from_uuid(cid),
                    marvel_core::Timestamp {
                        created_at,
                        updated_at: created_at,
                    },
                ))
            }
            None => {
                let row = sqlx::query(
                    r#"
                    SELECT user_id, character_id, created_at
                    FROM favorites
                    WHERE user_id = $1 AND character_id = $2
                    "#,
                )
                .bind(favorite.user_id.as_uuid())
                .bind(favorite.character_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

                let uid: uuid::Uuid = row
                    .try_get("user_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let cid: uuid::Uuid = row
                    .try_get("character_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let created_at: chrono::DateTime<chrono::Utc> = row
                    .try_get("created_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Favorite::with_created_at(
                    Id::from_uuid(uid),
                    Id::from_uuid(cid),
                    marvel_core::Timestamp {
                        created_at,
                        updated_at: created_at,
                    },
                ))
            }
        }
    }

    async fn delete(&self, user_id: &Id, character_id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM favorites WHERE user_id = $1 AND character_id = $2")
            .bind(user_id.as_uuid())
            .bind(character_id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn delete_by_user(&self, user_id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM favorites WHERE user_id = $1")
            .bind(user_id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
