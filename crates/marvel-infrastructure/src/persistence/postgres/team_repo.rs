use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{RepositoryError, TeamRepository};
use marvel_core::{Id, Paginated};
use marvel_domain::Team;

use crate::persistence::postgres::Database;

pub struct PostgresTeamRepository {
    pool: Arc<Database>,
}

impl PostgresTeamRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TeamRepository for PostgresTeamRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Team>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, name, description, created_at, updated_at
            FROM teams
            WHERE id = $1
            "#,
        )
        .bind(id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let created_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("created_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let updated_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("updated_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Some(Team::with_id(
                    Id::from_uuid(
                        r.try_get("id")
                            .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    ),
                    r.try_get("name")
                        .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    r.try_get("description")
                        .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                )))
            }
            None => Ok(None),
        }
    }

    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Team>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, name, description, created_at, updated_at
            FROM teams
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM teams")
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Team> = rows
            .iter()
            .filter_map(|r| {
                let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").ok()?;
                let updated_at: chrono::DateTime<chrono::Utc> = r.try_get("updated_at").ok()?;
                Some(Team::with_id(
                    Id::from_uuid(r.try_get("id").ok()?),
                    r.try_get("name").ok()?,
                    r.try_get("description").ok()?,
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                ))
            })
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Team>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, name, description, created_at, updated_at
            FROM teams
            WHERE name = $1
            "#,
        )
        .bind(name)
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let created_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("created_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let updated_at: chrono::DateTime<chrono::Utc> = r
                    .try_get("updated_at")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Some(Team::with_id(
                    Id::from_uuid(
                        r.try_get("id")
                            .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    ),
                    r.try_get("name")
                        .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    r.try_get("description")
                        .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                )))
            }
            None => Ok(None),
        }
    }

    async fn save(&self, team: &Team) -> Result<Team, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO teams (id, name, description, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                description = EXCLUDED.description,
                updated_at = EXCLUDED.updated_at
            RETURNING id, name, description, created_at, updated_at
            "#,
        )
        .bind(team.id.as_uuid())
        .bind(&team.name)
        .bind(&team.description)
        .bind(team.timestamps.created_at)
        .bind(team.timestamps.updated_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let created_at: chrono::DateTime<chrono::Utc> = saved
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = saved
            .try_get("updated_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(Team::with_id(
            Id::from_uuid(
                saved
                    .try_get("id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?,
            ),
            saved
                .try_get("name")
                .map_err(|e| RepositoryError::Database(e.to_string()))?,
            saved
                .try_get("description")
                .map_err(|e| RepositoryError::Database(e.to_string()))?,
            marvel_core::Timestamp {
                created_at,
                updated_at,
            },
        ))
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM teams WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_characters(&self, team_id: &Id) -> Result<usize, RepositoryError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM characters WHERE affiliation_id = $1")
                .bind(team_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn find_characters(
        &self,
        team_id: &Id,
    ) -> Result<Vec<marvel_domain::Character>, RepositoryError> {
        let rows = sqlx::query(
            r#"
            SELECT id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
            FROM characters
            WHERE affiliation_id = $1
            "#,
        )
        .bind(team_id.as_uuid())
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        use marvel_domain::enums::{Alignment, Status};
        use marvel_domain::value_objects::{Alias, RealName};

        let characters: Vec<marvel_domain::Character> = rows
            .iter()
            .filter_map(|r| {
                let id: uuid::Uuid = r.try_get("id").ok()?;
                let alias: String = r.try_get("alias").ok()?;
                let real_name: String = r.try_get("real_name").ok()?;
                let description: Option<String> = r.try_get("description").ok()?;
                let alignment_str: String = r.try_get("alignment").ok()?;
                let status_str: String = r.try_get("status").ok()?;
                let affiliation_id: Option<uuid::Uuid> = r.try_get("affiliation_id").ok()?;
                let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").ok()?;
                let updated_at: chrono::DateTime<chrono::Utc> = r.try_get("updated_at").ok()?;

                let alignment: Alignment = alignment_str.parse().ok()?;
                let status: Status = status_str.parse().ok()?;
                let alias = Alias::new(alias).ok()?;
                let real_name = RealName::new(real_name).ok()?;

                Some(marvel_domain::Character::with_id(
                    Id::from_uuid(id),
                    alias,
                    real_name,
                    description,
                    alignment,
                    status,
                    affiliation_id.map(Id::from_uuid),
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                ))
            })
            .collect();

        Ok(characters)
    }
}
