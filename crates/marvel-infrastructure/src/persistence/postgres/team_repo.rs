use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, values};

use marvel_application::{RepositoryError, TeamRepository};
use marvel_core::{Id, Paginated};
use marvel_domain::Team;

use crate::persistence::models::{CharacterModel, TeamModel, from_chrono, to_chrono};
use crate::persistence::postgres::Database;

pub struct PostgresTeamRepository {
    _pool: Arc<Database>,
}

impl PostgresTeamRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_team(model: &TeamModel) -> Result<Team, RepositoryError> {
        Ok(Team::with_id(
            Id::from_uuid(model.id),
            model.name.clone(),
            model.description.clone(),
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.updated_at),
            },
        ))
    }
}

#[async_trait]
impl TeamRepository for PostgresTeamRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Team>, RepositoryError> {
        let row: Option<TeamModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("teams")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_team(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Team>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<TeamModel> = conn
            .table("teams")
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("teams")
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Team> = rows
            .iter()
            .filter_map(|r| Self::model_to_team(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Team>, RepositoryError> {
        let row: Option<TeamModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("teams")
            .filter(col("name").eq(name))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_team(&r)?)),
            None => Ok(None),
        }
    }

    async fn save(&self, team: &Team) -> Result<Team, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("teams")
            .upsert(
                values! {
                    id: team.id.as_uuid(),
                    name: team.name.clone(),
                    description: team.description.clone(),
                    created_at: from_chrono(team.timestamps.created_at),
                    updated_at: from_chrono(team.timestamps.updated_at),
                },
                ["id"],
                values! {
                    name: team.name.clone(),
                    description: team.description.clone(),
                    updated_at: from_chrono(team.timestamps.updated_at),
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: TeamModel = conn
            .table("teams")
            .filter(col("id").eq(team.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved team".to_string())
            })?;

        Self::model_to_team(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("teams")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_characters(&self, team_id: &Id) -> Result<usize, RepositoryError> {
        let count: u64 = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("affiliation_id").eq(team_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn find_characters(
        &self,
        team_id: &Id,
    ) -> Result<Vec<marvel_domain::Character>, RepositoryError> {
        use marvel_domain::enums::{Alignment, Status};
        use marvel_domain::value_objects::{Alias, RealName};

        let rows: Vec<CharacterModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("characters")
            .filter(col("affiliation_id").eq(team_id.as_uuid()))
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
}
