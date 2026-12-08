use std::sync::Arc;

use async_trait::async_trait;
use sqlx::postgres::PgRow;
use sqlx::Row;

use marvel_application::{CharacterRepository, CharacterSummary, RepositoryError, TeamSummary};
use marvel_core::{Id, Paginated};
use marvel_domain::enums::{Alignment, PowerCategory, Status};
use marvel_domain::value_objects::{Alias, RealName};
use marvel_domain::{Character, Power};

use crate::persistence::postgres::Database;

pub struct PostgresCharacterRepository {
    pool: Arc<Database>,
}

impl PostgresCharacterRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }

    fn row_to_character(row: &PgRow) -> Result<Character, RepositoryError> {
        let id: uuid::Uuid = row
            .try_get("id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let alias: String = row
            .try_get("alias")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let real_name: String = row
            .try_get("real_name")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let description: Option<String> = row
            .try_get("description")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let alignment_str: String = row
            .try_get("alignment")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let status_str: String = row
            .try_get("status")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let affiliation_id: Option<uuid::Uuid> = row
            .try_get("affiliation_id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let created_at: chrono::DateTime<chrono::Utc> = row
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = row
            .try_get("updated_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let alignment: Alignment = alignment_str.parse().map_err(RepositoryError::Database)?;
        let status: Status = status_str.parse().map_err(RepositoryError::Database)?;
        let alias = Alias::new(alias).map_err(RepositoryError::Database)?;
        let real_name = RealName::new(real_name).map_err(RepositoryError::Database)?;

        Ok(Character::with_id(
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
    }
}

#[async_trait]
impl CharacterRepository for PostgresCharacterRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Character>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
            FROM characters
            WHERE id = $1
            "#,
        )
        .bind(id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::row_to_character(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_all(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
            FROM characters
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM characters")
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::row_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn search(
        &self,
        query: &marvel_application::queries::CharacterQuery,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (query.page - 1) * query.limit;

        let has_filters = query.filter.team_id.is_some()
            || query.filter.power_id.is_some()
            || query.filter.alignment.is_some()
            || query.filter.search.is_some();

        let rows = if has_filters {
            self.search_with_filters(query, offset).await?
        } else {
            sqlx::query(
                r#"
                SELECT id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
                FROM characters
                ORDER BY created_at DESC
                LIMIT $1 OFFSET $2
                "#,
            )
            .bind(query.limit as i64)
            .bind(offset as i64)
            .fetch_all(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
        };

        let total: i64 = if has_filters {
            self.count_with_filters(query).await?
        } else {
            sqlx::query_scalar("SELECT COUNT(*) FROM characters")
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?
        };

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::row_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, query.page, query.limit, total as u64))
    }

    async fn find_by_team(
        &self,
        team_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
            FROM characters
            WHERE affiliation_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(team_id.as_uuid())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM characters WHERE affiliation_id = $1")
                .bind(team_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::row_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn find_by_power(
        &self,
        power_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let rows = sqlx::query(
            r#"
            SELECT c.id, c.alias, c.real_name, c.description, c.alignment, c.status, c.affiliation_id, c.created_at, c.updated_at
            FROM characters c
            JOIN character_powers cp ON c.id = cp.character_id
            WHERE cp.power_id = $1
            ORDER BY c.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(power_id.as_uuid())
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM characters c
            JOIN character_powers cp ON c.id = cp.character_id
            WHERE cp.power_id = $1
            "#,
        )
        .bind(power_id.as_uuid())
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::row_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total as u64))
    }

    async fn save(&self, character: &Character) -> Result<Character, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO characters (id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (id) DO UPDATE SET
                alias = EXCLUDED.alias,
                real_name = EXCLUDED.real_name,
                description = EXCLUDED.description,
                alignment = EXCLUDED.alignment,
                status = EXCLUDED.status,
                affiliation_id = EXCLUDED.affiliation_id,
                updated_at = EXCLUDED.updated_at
            RETURNING id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at
            "#,
        )
        .bind(character.id.as_uuid())
        .bind(character.alias.as_str())
        .bind(character.real_name.as_str())
        .bind(&character.description)
        .bind(character.alignment.as_str())
        .bind(character.status.as_str())
        .bind(character.affiliation_id.map(|id| id.as_uuid()))
        .bind(character.timestamps.created_at)
        .bind(character.timestamps.updated_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Self::row_to_character(&saved)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM characters WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_powers(&self, character_id: &Id) -> Result<usize, RepositoryError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM character_powers WHERE character_id = $1")
                .bind(character_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn count_appearances(&self, character_id: &Id) -> Result<usize, RepositoryError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM appearances WHERE character_id = $1")
                .bind(character_id.as_uuid())
                .fetch_one(self.pool.pool())
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn find_powers_for_character(
        &self,
        character_id: &Id,
    ) -> Result<Vec<Power>, RepositoryError> {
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
            .filter_map(|r| {
                let id: uuid::Uuid = r.try_get("id").ok()?;
                let name: String = r.try_get("name").ok()?;
                let description: Option<String> = r.try_get("description").ok()?;
                let category_str: String = r.try_get("category").ok()?;
                let created_at: chrono::DateTime<chrono::Utc> = r.try_get("created_at").ok()?;
                let updated_at: chrono::DateTime<chrono::Utc> = r.try_get("updated_at").ok()?;

                let category: PowerCategory = category_str.parse().ok()?;

                Some(Power::with_id(
                    Id::from_uuid(id),
                    name,
                    description,
                    category,
                    marvel_core::Timestamp {
                        created_at,
                        updated_at,
                    },
                ))
            })
            .collect();

        Ok(powers)
    }

    async fn find_summaries(&self, ids: &[Id]) -> Result<Vec<CharacterSummary>, RepositoryError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let uuids: Vec<uuid::Uuid> = ids.iter().map(|id| id.as_uuid()).collect();
        let rows = sqlx::query(
            r#"
            SELECT id, alias, real_name, alignment, status
            FROM characters
            WHERE id = ANY($1)
            "#,
        )
        .bind(&uuids)
        .fetch_all(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let summaries: Vec<CharacterSummary> = rows
            .iter()
            .filter_map(|r| {
                let id: uuid::Uuid = r.try_get("id").ok()?;
                let alias: String = r.try_get("alias").ok()?;
                let real_name: String = r.try_get("real_name").ok()?;
                let alignment_str: String = r.try_get("alignment").ok()?;
                let status_str: String = r.try_get("status").ok()?;

                let alignment: Alignment = alignment_str.parse().ok()?;
                let status: Status = status_str.parse().ok()?;

                Some(CharacterSummary {
                    id: Id::from_uuid(id),
                    alias,
                    real_name,
                    alignment,
                    status,
                })
            })
            .collect();

        Ok(summaries)
    }

    async fn find_team_summary(
        &self,
        team_id: &Id,
    ) -> Result<Option<TeamSummary>, RepositoryError> {
        let row = sqlx::query("SELECT id, name FROM teams WHERE id = $1")
            .bind(team_id.as_uuid())
            .fetch_optional(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => {
                let id: uuid::Uuid = r
                    .try_get("id")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                let name: String = r
                    .try_get("name")
                    .map_err(|e| RepositoryError::Database(e.to_string()))?;
                Ok(Some(TeamSummary {
                    id: Id::from_uuid(id),
                    name,
                }))
            }
            None => Ok(None),
        }
    }

    async fn assign_power(&self, character_id: &Id, power_id: &Id) -> Result<(), RepositoryError> {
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

    async fn unassign_power(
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

    async fn replace_powers(
        &self,
        character_id: &Id,
        power_ids: &[Id],
    ) -> Result<(), RepositoryError> {
        let mut tx = self
            .pool
            .pool()
            .begin()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        sqlx::query("DELETE FROM character_powers WHERE character_id = $1")
            .bind(character_id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        for power_id in power_ids {
            sqlx::query(
                r#"
                INSERT INTO character_powers (character_id, power_id)
                VALUES ($1, $2)
                ON CONFLICT DO NOTHING
                "#,
            )
            .bind(character_id.as_uuid())
            .bind(power_id.as_uuid())
            .execute(&mut *tx)
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        tx.commit()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}

impl PostgresCharacterRepository {
    async fn search_with_filters(
        &self,
        query: &marvel_application::queries::CharacterQuery,
        offset: u64,
    ) -> Result<Vec<PgRow>, RepositoryError> {
        let mut sql = r#"
            SELECT DISTINCT c.id, c.alias, c.real_name, c.description, c.alignment, c.status, c.affiliation_id, c.created_at, c.updated_at
            FROM characters c
        "#.to_string();
        let mut param_count: i32 = 0;

        if query.filter.power_id.is_some() {
            sql.push_str(" LEFT JOIN character_powers cp ON c.id = cp.character_id ");
        }

        let mut conditions: Vec<String> = Vec::new();

        if let Some(_team_id) = &query.filter.team_id {
            param_count += 1;
            conditions.push(format!("c.affiliation_id = ${}", param_count));
        }
        if query.filter.power_id.is_some() {
            param_count += 1;
            conditions.push(format!("cp.power_id = ${}", param_count));
        }
        if let Some(_alignment) = &query.filter.alignment {
            param_count += 1;
            conditions.push(format!("c.alignment = ${}", param_count));
        }
        if let Some(_search) = &query.filter.search {
            param_count += 1;
            conditions.push(format!(
                "(c.alias ILIKE ${} OR c.real_name ILIKE ${})",
                param_count,
                param_count + 1
            ));
            param_count += 1;
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        param_count += 1;
        sql.push_str(&format!(
            " ORDER BY c.created_at DESC LIMIT ${} OFFSET ${}",
            param_count,
            param_count + 1
        ));

        let mut query_builder = sqlx::query(sqlx::AssertSqlSafe(sql));
        if let Some(team_id) = &query.filter.team_id {
            query_builder = query_builder.bind(team_id.as_uuid());
        }
        if let Some(power_id) = &query.filter.power_id {
            query_builder = query_builder.bind(power_id.as_uuid());
        }
        if let Some(alignment) = &query.filter.alignment {
            query_builder = query_builder.bind(alignment.as_str());
        }
        if let Some(search) = &query.filter.search {
            let pattern = format!("%{}%", search);
            query_builder = query_builder.bind(pattern.clone()).bind(pattern);
        }
        query_builder = query_builder.bind(query.limit as i64).bind(offset as i64);

        query_builder
            .fetch_all(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))
    }

    async fn count_with_filters(
        &self,
        query: &marvel_application::queries::CharacterQuery,
    ) -> Result<i64, RepositoryError> {
        let mut sql = r#"SELECT COUNT(DISTINCT c.id) FROM characters c "#.to_string();
        let mut param_count: i32 = 0;

        if query.filter.power_id.is_some() {
            sql.push_str(" LEFT JOIN character_powers cp ON c.id = cp.character_id ");
        }

        let mut conditions: Vec<String> = Vec::new();

        if let Some(_team_id) = &query.filter.team_id {
            param_count += 1;
            conditions.push(format!("c.affiliation_id = ${}", param_count));
        }
        if query.filter.power_id.is_some() {
            param_count += 1;
            conditions.push(format!("cp.power_id = ${}", param_count));
        }
        if let Some(_alignment) = &query.filter.alignment {
            param_count += 1;
            conditions.push(format!("c.alignment = ${}", param_count));
        }
        if let Some(_search) = &query.filter.search {
            param_count += 1;
            conditions.push(format!(
                "(c.alias ILIKE ${} OR c.real_name ILIKE ${})",
                param_count,
                param_count + 1
            ));
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        let mut query_builder = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql));
        if let Some(team_id) = &query.filter.team_id {
            query_builder = query_builder.bind(team_id.as_uuid());
        }
        if let Some(power_id) = &query.filter.power_id {
            query_builder = query_builder.bind(power_id.as_uuid());
        }
        if let Some(alignment) = &query.filter.alignment {
            query_builder = query_builder.bind(alignment.as_str());
        }
        if let Some(search) = &query.filter.search {
            let pattern = format!("%{}%", search);
            query_builder = query_builder.bind(pattern.clone()).bind(pattern);
        }

        query_builder
            .fetch_one(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))
    }
}
