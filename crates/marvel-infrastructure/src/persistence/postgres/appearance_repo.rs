use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{AppearanceRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::enums::MediaType;
use marvel_domain::Appearance;

use crate::persistence::postgres::Database;

pub struct PostgresAppearanceRepository {
    pool: Arc<Database>,
}

impl PostgresAppearanceRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }

    fn row_to_appearance(row: &sqlx::postgres::PgRow) -> Result<Appearance, RepositoryError> {
        let id: uuid::Uuid = row
            .try_get("id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let character_id: uuid::Uuid = row
            .try_get("character_id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let title: String = row
            .try_get("title")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let media_type_str: String = row
            .try_get("media_type")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let release_date: Option<chrono::NaiveDate> = row
            .try_get("release_date")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let created_at: chrono::DateTime<chrono::Utc> = row
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let media_type: MediaType = media_type_str.parse().map_err(RepositoryError::Database)?;

        Ok(Appearance::with_id(
            Id::from_uuid(id),
            Id::from_uuid(character_id),
            title,
            media_type,
            release_date,
            marvel_core::Timestamp {
                created_at,
                updated_at: created_at,
            },
        ))
    }
}

#[async_trait]
impl AppearanceRepository for PostgresAppearanceRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Appearance>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, character_id, title, media_type, release_date, created_at
            FROM appearances
            WHERE id = $1
            "#,
        )
        .bind(id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::row_to_appearance(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_by_character(
        &self,
        character_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Appearance>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, character_id, title, media_type, release_date, created_at
            FROM appearances
            WHERE character_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(character_id.as_uuid())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM appearances WHERE character_id = $1")
                .bind(character_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Appearance> = rows
            .iter()
            .filter_map(|r| Self::row_to_appearance(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn save(&self, appearance: &Appearance) -> Result<Appearance, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO appearances (id, character_id, title, media_type, release_date, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE SET
                character_id = EXCLUDED.character_id,
                title = EXCLUDED.title,
                media_type = EXCLUDED.media_type,
                release_date = EXCLUDED.release_date
            RETURNING id, character_id, title, media_type, release_date, created_at
            "#,
        )
        .bind(appearance.id.as_uuid())
        .bind(appearance.character_id.as_uuid())
        .bind(&appearance.title)
        .bind(appearance.media_type.as_str())
        .bind(appearance.release_date)
        .bind(appearance.created_at.created_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Self::row_to_appearance(&saved)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM appearances WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
