use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, raw, values};

use marvel_application::{RepositoryError, RosterRepository};
use marvel_core::{Id, Paginated};
use marvel_domain::{CustomRoster, RosterCharacter};

use crate::persistence::models::{
    CharacterModel, RosterCharacterModel, RosterModel, from_chrono, to_chrono,
};
use crate::persistence::postgres::Database;

pub struct PostgresRosterRepository {
    _pool: Arc<Database>,
}

impl PostgresRosterRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_roster(model: &RosterModel) -> Result<CustomRoster, RepositoryError> {
        Ok(CustomRoster::with_id(
            Id::from_uuid(model.id),
            Id::from_uuid(model.user_id),
            model.name.clone(),
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.updated_at),
            },
        ))
    }
}

#[async_trait]
impl RosterRepository for PostgresRosterRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<CustomRoster>, RepositoryError> {
        let row: Option<RosterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("custom_rosters")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_roster(&r)?)),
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
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<RosterModel> = conn
            .table("custom_rosters")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("custom_rosters")
            .filter(col("user_id").eq(user_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<CustomRoster> = rows
            .iter()
            .filter_map(|r| Self::model_to_roster(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn save(&self, roster: &CustomRoster) -> Result<CustomRoster, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("custom_rosters")
            .upsert(
                values! {
                    id: roster.id.as_uuid(),
                    user_id: roster.user_id.as_uuid(),
                    name: roster.name.clone(),
                    created_at: from_chrono(roster.timestamps.created_at),
                    updated_at: from_chrono(roster.timestamps.updated_at),
                },
                ["id"],
                values! {
                    name: roster.name.clone(),
                    updated_at: from_chrono(roster.timestamps.updated_at),
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: RosterModel = conn
            .table("custom_rosters")
            .filter(col("id").eq(roster.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved roster".to_string())
            })?;

        Self::model_to_roster(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("custom_rosters")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn add_character(
        &self,
        roster_id: &Id,
        character_id: &Id,
    ) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("roster_characters")
            .insert_or_ignore(values! {
                roster_id: roster_id.as_uuid(),
                character_id: character_id.as_uuid(),
            })
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn remove_character(
        &self,
        roster_id: &Id,
        character_id: &Id,
    ) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("roster_characters")
            .filter(col("roster_id").eq(roster_id.as_uuid()))
            .filter(col("character_id").eq(character_id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn find_characters(
        &self,
        roster_id: &Id,
    ) -> Result<Vec<marvel_domain::Character>, RepositoryError> {
        use marvel_domain::enums::{Alignment, Status};
        use marvel_domain::value_objects::{Alias, RealName};

        let rows: Vec<CharacterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .join(
                "roster_characters",
                raw!("characters.id = roster_characters.character_id"),
            )
            .filter(col("roster_characters.roster_id").eq(roster_id.as_uuid()))
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let characters: Vec<marvel_domain::Character> = rows
            .iter()
            .filter_map(|r| {
                let alignment: Alignment = r.alignment.parse().ok()?;
                let status: Status = r.status.parse().ok()?;
                let alias = Alias::new(r.alias.clone()).ok()?;
                let real_name = RealName::new(r.real_name.clone()).ok()?;

                Some(
                    marvel_domain::Character::with_id(
                        Id::from_uuid(r.id),
                        alias,
                        real_name,
                        r.description.clone(),
                        alignment,
                        status,
                        r.affiliation_id.map(Id::from_uuid),
                        marvel_core::Timestamp {
                            created_at: to_chrono(r.created_at),
                            updated_at: to_chrono(r.updated_at),
                        },
                    )
                    .with_media(r.image_url.clone(), r.external_id.clone()),
                )
            })
            .collect();

        Ok(characters)
    }

    async fn find_roster_characters(
        &self,
        roster_id: &Id,
    ) -> Result<Vec<RosterCharacter>, RepositoryError> {
        let rows: Vec<RosterCharacterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("roster_characters")
            .filter(col("roster_id").eq(roster_id.as_uuid()))
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let roster_chars: Vec<RosterCharacter> = rows
            .iter()
            .map(|r| {
                RosterCharacter::new(Id::from_uuid(r.roster_id), Id::from_uuid(r.character_id))
            })
            .collect();

        Ok(roster_chars)
    }
}
