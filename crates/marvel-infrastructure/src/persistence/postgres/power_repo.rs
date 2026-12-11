use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, raw, values};

use marvel_application::{PowerRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::Power;
use marvel_domain::enums::PowerCategory;

use crate::persistence::models::{PowerModel, from_chrono, to_chrono};
use crate::persistence::postgres::Database;

pub struct PostgresPowerRepository {
    _pool: Arc<Database>,
}

impl PostgresPowerRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_power(model: &PowerModel) -> Result<Power, RepositoryError> {
        let category: PowerCategory = model.category.parse().map_err(RepositoryError::Database)?;

        Ok(Power::with_id(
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
impl PowerRepository for PostgresPowerRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Power>, RepositoryError> {
        let row: Option<PowerModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("powers")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_power(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_all(&self, page: u64, limit: u64) -> Result<Paginated<Power>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<PowerModel> = conn
            .table("powers")
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("powers")
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::model_to_power(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn find_by_category(
        &self,
        category: &str,
        page: u64,
        limit: u64,
    ) -> Result<Paginated<Power>, RepositoryError> {
        let offset = (page - 1) * limit;
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<PowerModel> = conn
            .table("powers")
            .filter(col("category").eq(category))
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("powers")
            .filter(col("category").eq(category))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::model_to_power(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn save(&self, power: &Power) -> Result<Power, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("powers")
            .upsert(
                values! {
                    id: power.id.as_uuid(),
                    name: power.name.clone(),
                    description: power.description.clone(),
                    category: power.category.as_str().to_string(),
                    created_at: from_chrono(power.timestamps.created_at),
                    updated_at: from_chrono(power.timestamps.updated_at),
                },
                ["id"],
                values! {
                    name: power.name.clone(),
                    description: power.description.clone(),
                    category: power.category.as_str().to_string(),
                    updated_at: from_chrono(power.timestamps.updated_at),
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: PowerModel = conn
            .table("powers")
            .filter(col("id").eq(power.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved power".to_string())
            })?;

        Self::model_to_power(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("powers")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }

    async fn count_characters(&self, power_id: &Id) -> Result<usize, RepositoryError> {
        let count: u64 = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("character_powers")
            .filter(col("power_id").eq(power_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(count as usize)
    }

    async fn assign_to_character(
        &self,
        character_id: &Id,
        power_id: &Id,
    ) -> Result<(), RepositoryError> {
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

    async fn unassign_from_character(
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

    async fn find_by_character(&self, character_id: &Id) -> Result<Vec<Power>, RepositoryError> {
        let rows: Vec<PowerModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("powers")
            .join(
                "character_powers",
                raw!("powers.id = character_powers.power_id"),
            )
            .filter(col("character_powers.character_id").eq(character_id.as_uuid()))
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let powers: Vec<Power> = rows
            .iter()
            .filter_map(|r| Self::model_to_power(r).ok())
            .collect();

        Ok(powers)
    }
}
