use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, values};

use marvel_application::{AppearanceRepository, RepositoryError};
use marvel_core::{Id, Paginated};
use marvel_domain::Appearance;
use marvel_domain::enums::MediaType;

use crate::persistence::models::{AppearanceModel, from_chrono, to_chrono};
use crate::persistence::postgres::Database;

pub struct PostgresAppearanceRepository {
    _pool: Arc<Database>,
}

impl PostgresAppearanceRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_appearance(model: &AppearanceModel) -> Result<Appearance, RepositoryError> {
        let media_type: MediaType = model
            .media_type
            .parse()
            .map_err(RepositoryError::Database)?;

        let release_date = model.release_date.and_then(|d| {
            chrono::NaiveDate::from_ymd_opt(d.year().into(), d.month() as u32, d.day() as u32)
        });

        Ok(Appearance::with_id(
            Id::from_uuid(model.id),
            Id::from_uuid(model.character_id),
            model.title.clone(),
            media_type,
            release_date,
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.created_at),
            },
        ))
    }
}

#[async_trait]
impl AppearanceRepository for PostgresAppearanceRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<Appearance>, RepositoryError> {
        let row: Option<AppearanceModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("appearances")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_appearance(&r)?)),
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
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let rows: Vec<AppearanceModel> = conn
            .table("appearances")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .order_by(col("created_at").desc())
            .limit(limit)
            .offset(offset)
            .get()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let total: u64 = conn
            .table("appearances")
            .filter(col("character_id").eq(character_id.as_uuid()))
            .count()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let data: Vec<Appearance> = rows
            .iter()
            .filter_map(|r| Self::model_to_appearance(r).ok())
            .collect();

        Ok(Paginated::new(data, page, limit, total))
    }

    async fn save(&self, appearance: &Appearance) -> Result<Appearance, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let release_date = appearance.release_date.and_then(|d| {
            use chrono::Datelike;
            laravel::time::civil::Date::new(d.year() as i16, d.month() as i8, d.day() as i8).ok()
        });

        conn.table("appearances")
            .upsert(
                values! {
                    id: appearance.id.as_uuid(),
                    character_id: appearance.character_id.as_uuid(),
                    title: appearance.title.clone(),
                    media_type: appearance.media_type.as_str().to_string(),
                    release_date: release_date,
                    created_at: from_chrono(appearance.created_at.created_at),
                },
                ["id"],
                values! {
                    character_id: appearance.character_id.as_uuid(),
                    title: appearance.title.clone(),
                    media_type: appearance.media_type.as_str().to_string(),
                    release_date: release_date,
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: AppearanceModel = conn
            .table("appearances")
            .filter(col("id").eq(appearance.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved appearance".to_string())
            })?;

        Self::model_to_appearance(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("appearances")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
