use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, values};

use marvel_application::{CharacterRepository, CharacterSummary, RepositoryError, TeamSummary};
use marvel_core::{Id, Paginated};
use marvel_domain::enums::{Alignment, PowerCategory, Status};
use marvel_domain::value_objects::{Alias, RealName};
use marvel_domain::{Character, Power};

use crate::persistence::models::{
    CharacterModel, CharacterSummaryRow, PowerModel, TeamSummaryRow, from_chrono, to_chrono,
};
use crate::persistence::postgres::Database;

pub struct PostgresCharacterRepository {
    _pool: Arc<Database>,
}

impl PostgresCharacterRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_character(model: &CharacterModel) -> Result<Character, RepositoryError> {
        let alignment: Alignment = model.alignment.parse().map_err(RepositoryError::Database)?;
        let status: Status = model.status.parse().map_err(RepositoryError::Database)?;
        let alias = Alias::new(model.alias.clone()).map_err(RepositoryError::Database)?;
        let real_name =
            RealName::new(model.real_name.clone()).map_err(RepositoryError::Database)?;

        Ok(Character::with_id(
            Id::from_uuid(model.id),
            alias,
            real_name,
            model.description.clone(),
            alignment,
            status,
            model.affiliation_id.map(Id::from_uuid),
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.updated_at),
            },
        )
        .with_media(model.image_url.clone(), model.external_id.clone()))
    }

    fn power_model_to_power(model: &PowerModel) -> Option<Power> {
        let category: PowerCategory = model.category.parse().ok()?;
        Some(Power::with_id(
            Id::from_uuid(model.id),
            model.name.clone(),
            model.description.clone(),
            category,
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.updated_at),
            },
        ))
    }
}

#[async_trait]
impl CharacterRepository for PostgresCharacterRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Character>, RepositoryError> {
        let row: Option<CharacterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_character(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_by_external_id(
        &self,
        external_id: &str,
    ) -> Result<Option<Character>, RepositoryError> {
        let row: Option<CharacterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("external_id").eq(external_id))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        row.map(|r| Self::model_to_character(&r)).transpose()
    }

    async fn find_all(
        &self,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<CharacterModel> = conn
            .table("characters")
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("characters")
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::model_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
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

        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<CharacterModel> = if has_filters {
            self.search_with_filters(query, &conn, offset).await?
        } else {
            conn.table("characters")
                .order_by(col("created_at").desc())
                .limit(query.limit)
                .offset(offset)
                .get()
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?
        };

        let total: u64 = if has_filters {
            self.count_with_filters(query, &conn).await?
        } else {
            conn.table("characters")
                .count()
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?
        };

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::model_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, query.page, query.limit, total))
    }

    async fn find_by_team(
        &self,
        team_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<CharacterModel> = conn
            .table("characters")
            .filter(col("affiliation_id").eq(team_id.as_uuid()))
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("characters")
            .filter(col("affiliation_id").eq(team_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::model_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn find_by_power(
        &self,
        power_id: &Id,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Character>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<CharacterModel> = conn
            .table("characters")
            .join(
                "character_powers",
                laravel::db::raw!("characters.id = character_powers.character_id"),
            )
            .filter(col("character_powers.power_id").eq(power_id.as_uuid()))
            .order_by(col("characters.created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("characters")
            .join(
                "character_powers",
                laravel::db::raw!("characters.id = character_powers.character_id"),
            )
            .filter(col("character_powers.power_id").eq(power_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Character> = rows
            .iter()
            .filter_map(|r| Self::model_to_character(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn save(&self, character: &Character) -> Result<Character, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("characters")
            .upsert(
                values! {
                    id: character.id.as_uuid(),
                    alias: character.alias.as_str().to_string(),
                    real_name: character.real_name.as_str().to_string(),
                    description: character.description.clone(),
                    alignment: character.alignment.as_str().to_string(),
                    status: character.status.as_str().to_string(),
                    affiliation_id: character.affiliation_id.map(|id| id.as_uuid()),
                    image_url: character.image_url.clone(),
                    external_id: character.external_id.clone(),
                    created_at: from_chrono(character.timestamps.created_at),
                    updated_at: from_chrono(character.timestamps.updated_at),
                },
                ["id"],
                values! {
                    alias: character.alias.as_str().to_string(),
                    real_name: character.real_name.as_str().to_string(),
                    description: character.description.clone(),
                    alignment: character.alignment.as_str().to_string(),
                    status: character.status.as_str().to_string(),
                    affiliation_id: character.affiliation_id.map(|id| id.as_uuid()),
                    image_url: character.image_url.clone(),
                    external_id: character.external_id.clone(),
                    updated_at: from_chrono(character.timestamps.updated_at),
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: CharacterModel = conn
            .table("characters")
            .filter(col("id").eq(character.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved character".to_string())
            })?;

        Self::model_to_character(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_powers(&self, character_id: &Id) -> Result<usize, RepositoryError> {
        let count: u64 = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("character_powers")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn count_appearances(&self, character_id: &Id) -> Result<usize, RepositoryError> {
        let count: u64 = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("appearances")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn find_powers_for_character(
        &self,
        character_id: &Id,
    ) -> Result<Vec<Power>, RepositoryError> {
        let rows: Vec<PowerModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("powers")
            .join(
                "character_powers",
                laravel::db::raw!("powers.id = character_powers.power_id"),
            )
            .filter(col("character_powers.character_id").eq(character_id.as_uuid()))
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let powers: Vec<Power> = rows.iter().filter_map(Self::power_model_to_power).collect();

        Ok(powers)
    }

    async fn find_summaries(&self, ids: &[Id]) -> Result<Vec<CharacterSummary>, RepositoryError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let uuids: Vec<uuid::Uuid> = ids.iter().map(|id| id.as_uuid()).collect();
        let rows: Vec<CharacterSummaryRow> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("id").is_in(uuids))
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let summaries: Vec<CharacterSummary> = rows
            .iter()
            .filter_map(|r| {
                let alignment: Alignment = r.alignment.parse().ok()?;
                let status: Status = r.status.parse().ok()?;
                Some(CharacterSummary {
                    id: Id::from_uuid(r.id),
                    alias: r.alias.clone(),
                    real_name: r.real_name.clone(),
                    alignment,
                    status,
                    image_url: r.image_url.clone(),
                })
            })
            .collect();

        Ok(summaries)
    }

    async fn find_team_summary(
        &self,
        team_id: &Id,
    ) -> Result<Option<TeamSummary>, RepositoryError> {
        let row: Option<TeamSummaryRow> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("teams")
            .filter(col("id").eq(team_id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(TeamSummary {
                id: Id::from_uuid(r.id),
                name: r.name,
            })),
            None => Ok(None),
        }
    }

    async fn assign_power(&self, character_id: &Id, power_id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("character_powers")
            .insert_or_ignore(values! {
                character_id: character_id.as_uuid(),
                power_id: power_id.as_uuid(),
            })
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn unassign_power(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("character_powers")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .filter(col("power_id").eq(power_id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn replace_powers(
        &self,
        character_id: &Id,
        power_ids: &[Id],
    ) -> Result<(), RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("character_powers")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        for power_id in power_ids {
            conn.table("character_powers")
                .insert_or_ignore(values! {
                    character_id: character_id.as_uuid(),
                    power_id: power_id.as_uuid(),
                })
                .await
                .map_err(|e| RepositoryError::Database(e.to_string()))?;
        }

        Ok(())
    }
}

impl PostgresCharacterRepository {
    async fn search_with_filters(
        &self,
        query: &marvel_application::queries::CharacterQuery,
        conn: &laravel::db::Connection,
        offset: u64,
    ) -> Result<Vec<CharacterModel>, RepositoryError> {
        let mut builder = conn.table("characters");

        if query.filter.power_id.is_some() {
            builder = builder.left_join(
                "character_powers",
                laravel::db::raw!("characters.id = character_powers.character_id"),
            );
        }

        if let Some(team_id) = &query.filter.team_id {
            builder = builder.filter(col("characters.affiliation_id").eq(team_id.as_uuid()));
        }
        if let Some(power_id) = &query.filter.power_id {
            builder = builder.filter(col("character_powers.power_id").eq(power_id.as_uuid()));
        }
        if let Some(alignment) = &query.filter.alignment {
            builder = builder.filter(col("characters.alignment").eq(alignment.as_str()));
        }
        if let Some(search) = &query.filter.search {
            let pattern = format!("%{}%", search);
            builder = builder.filter(
                col("characters.alias").like(&pattern) | col("characters.real_name").like(&pattern),
            );
        }

        builder
            .order_by(col("characters.created_at").desc())
            .limit(query.limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))
    }

    async fn count_with_filters(
        &self,
        query: &marvel_application::queries::CharacterQuery,
        conn: &laravel::db::Connection,
    ) -> Result<u64, RepositoryError> {
        let mut builder = conn.table("characters");

        if query.filter.power_id.is_some() {
            builder = builder.left_join(
                "character_powers",
                laravel::db::raw!("characters.id = character_powers.character_id"),
            );
        }

        if let Some(team_id) = &query.filter.team_id {
            builder = builder.filter(col("characters.affiliation_id").eq(team_id.as_uuid()));
        }
        if let Some(power_id) = &query.filter.power_id {
            builder = builder.filter(col("character_powers.power_id").eq(power_id.as_uuid()));
        }
        if let Some(alignment) = &query.filter.alignment {
            builder = builder.filter(col("characters.alignment").eq(alignment.as_str()));
        }
        if let Some(search) = &query.filter.search {
            let pattern = format!("%{}%", search);
            builder = builder.filter(
                col("characters.alias").like(&pattern) | col("characters.real_name").like(&pattern),
            );
        }

        builder
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))
    }
}
