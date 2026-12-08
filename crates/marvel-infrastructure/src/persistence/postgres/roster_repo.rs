use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{RepositoryError, RosterRepository};
use marvel_core::{Id, Paginated};
use marvel_domain::{CustomRoster, RosterCharacter};

use crate::persistence::postgres::Database;

pub struct PostgresRosterRepository {
    pool: Arc<Database>,
}

impl PostgresRosterRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RosterRepository for PostgresRosterRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<CustomRoster>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, user_id, name, created_at, updated_at
            FROM custom_rosters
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
                Ok(Some(CustomRoster::with_id(
                    Id::from_uuid(
                        r.try_get("id")
                            .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    ),
                    Id::from_uuid(
                        r.try_get("user_id")
                            .map_err(|e| RepositoryError::Database(e.to_string()))?,
                    ),
                    r.try_get("name")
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

    async fn find_by_user(
        &self,
        user_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<CustomRoster>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, user_id, name, created_at, updated_at
            FROM custom_rosters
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

        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM custom_rosters WHERE user_id = $1")
                .bind(user_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<CustomRoster> = rows
            .iter()
            .filter_map(|r| {
                let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").ok()?;
                let updated_at: chrono::DateTime<chrono::Utc> = r.try_get("updated_at").ok()?;
                Some(CustomRoster::with_id(
                    Id::from_uuid(r.try_get("id").ok()?),
                    Id::from_uuid(r.try_get("user_id").ok()?),
                    r.try_get("name").ok()?,
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                ))
            })
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn save(&self, roster: &CustomRoster) -> Result<CustomRoster, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO custom_rosters (id, user_id, name, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO UPDATE SET
                name = EXCLUDED.name,
                updated_at = EXCLUDED.updated_at
            RETURNING id, user_id, name, created_at, updated_at
            "#,
        )
        .bind(roster.id.as_uuid())
        .bind(roster.user_id.as_uuid())
        .bind(&roster.name)
        .bind(roster.timestamps.created_at)
        .bind(roster.timestamps.updated_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let created_at: chrono::DateTime<chrono::Utc> = saved
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = saved
            .try_get("updated_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Ok(CustomRoster::with_id(
            Id::from_uuid(
                saved
                    .try_get("id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?,
            ),
            Id::from_uuid(
                saved
                    .try_get("user_id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?,
            ),
            saved
                .try_get("name")
                .map_err(|e| RepositoryError::Database(e.to_string()))?,
            marvel_core::Timestamp {
                created_at,
                updated_at,
            },
        ))
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM custom_rosters WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn add_character(
        &self,
        roster_id: &Id,
        character_id: &Id,
    ) -> Result<(), RepositoryError> {
        sqlx::query(
            r#"
            INSERT INTO roster_characters (roster_id, character_id)
            VALUES ($1, $2)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(roster_id.as_uuid())
        .bind(character_id.as_uuid())
        .execute(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn remove_character(
        &self,
        roster_id: &Id,
        character_id: &Id,
    ) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM roster_characters WHERE roster_id = $1 AND character_id = $2")
            .bind(roster_id.as_uuid())
            .bind(character_id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn find_characters(
        &self,
        roster_id: &Id,
    ) -> Result<Vec<marvel_domain::Character>, RepositoryError> {
        let rows = sqlx::query(
            r#"
            SELECT c.id, c.alias, c.real_name, c.description, c.alignment, c.status, c.affiliation_id, c.created_at, c.updated_at
            FROM characters c
            JOIN roster_characters rc ON c.id = rc.character_id
            WHERE rc.roster_id = $1
            "#,
        )
        .bind(roster_id.as_uuid())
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

    async fn find_roster_characters(
        &self,
        roster_id: &Id,
    ) -> Result<Vec<RosterCharacter>, RepositoryError> {
        let rows = sqlx::query(
            r#"
            SELECT roster_id, character_id
            FROM roster_characters
            WHERE roster_id = $1
            "#,
        )
        .bind(roster_id.as_uuid())
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let roster_chars: Vec<RosterCharacter> = rows
            .iter()
            .filter_map(|r| {
                let roster_id: uuid::Uuid = r.try_get("roster_id").ok()?;
                let character_id: uuid::Uuid = r.try_get("character_id").ok()?;
                Some(RosterCharacter::new(
                    Id::from_uuid(roster_id),
                    Id::from_uuid(character_id),
                ))
            })
            .collect();

        Ok(roster_chars)
    }
}
