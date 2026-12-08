use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{PowerRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::enums::PowerCategory;
use marvel_domain::Power;

use crate::persistence::postgres::Database;

pub struct PostgresPowerRepository {
    pool: Arc<Database>,
}

impl PostgresPowerRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }

    fn row_to_power(row: &sqlx::postgres::PgRow) -> Result<Power, RepositoryError> {
        let id: uuid::Uuid = row
            .try_get("id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let name: String = row
            .try_get("name")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let description: Option<String> = row
            .try_get("description")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let category_str: String = row
            .try_get("category")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let created_at: chrono::DateTime<chrono::Utc> = row
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = row
            .try_get("updated_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let category: PowerCategory = category_str.parse().map_err(RepositoryError::Database)?;

        Ok(Power::with_id(
            Id::from_uuid(id),
            name,
            description,
            category,
            marvel_core::Timestamp {
                created_at,
                updated_at,
            },
        ))
    }
}

#[async_trait]
impl PowerRepository for PostgresPowerRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Power>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, name, description, category, created_at, updated_at
            FROM powers
            WHERE id = $1
            "#,
        )
        .bind(id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::row_to_power(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Power>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, name, description, category, created_at, updated_at
            FROM powers
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM powers")
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::row_to_power(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn find_by_category(
        &self,
        category: &str,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Power>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, name, description, category, created_at, updated_at
            FROM powers
            WHERE category = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(category)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM powers WHERE category = $1")
            .bind(category)
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::row_to_power(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn save(&self, power: &Power) -> Result<Power, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO powers (id, name, description, category, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                description = EXCLUDED.description,
                category = EXCLUDED.category,
                updated_at = EXCLUDED.updated_at
            RETURNING id, name, description, category, created_at, updated_at
            "#,
        )
        .bind(power.id.as_uuid())
        .bind(&power.name)
        .bind(&power.description)
        .bind(power.category.as_str())
        .bind(power.timestamps.created_at)
        .bind(power.timestamps.updated_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Self::row_to_power(&saved)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM powers WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_characters(&self, power_id: &Id) -> Result<usize, RepositoryError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM character_powers WHERE power_id = $1")
                .bind(power_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn assign_to_character(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            r#"
            INSERT INTO character_powers (character_id, power_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(character_id.as_uuid())
        .bind(power_id.as_uuid())
        .execute(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn unassign_from_character(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM character_powers WHERE character_id = $1 AND power_id = $2")
            .bind(character_id.as_uuid())
            .bind(power_id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn find_by_character(&self, character_id: &Id) -> Result<Vec<Power>, RepositoryError> {
        let rows = sqlx::query(
            r#"
            SELECT p.id, p.name, p.description, p.category, p.created_at, p.updated_at
            FROM powers p
            JOIN character_powers cp ON p.id = cp.power_id
            WHERE cp.character_id = $1
            "#,
        )
        .bind(character_id.as_uuid())
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let powers: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::row_to_power(r).ok())
            .collect();

        Ok(powers)
    }
}
