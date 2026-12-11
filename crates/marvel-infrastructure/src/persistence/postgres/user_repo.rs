use std::sync::Arc;

use async_trait::async_trait;
use laravel::db::{col, values};

use marvel_application::{RepositoryError, UserRepository};
use marvel_core::Id;
use marvel_domain::User;
use marvel_domain::enums::Role;
use marvel_domain::value_objects::Email;

use crate::persistence::models::{UserModel, from_chrono, to_chrono};
use crate::persistence::postgres::Database;

pub struct PostgresUserRepository {
    _pool: Arc<Database>,
}

impl PostgresUserRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { _pool: pool }
    }

    fn model_to_user(model: &UserModel) -> Result<User, RepositoryError> {
        let email = Email::new(model.email.clone()).map_err(RepositoryError::Database)?;
        let role: Role = model.role.parse().map_err(RepositoryError::Database)?;

        Ok(User::with_id(
            Id::from_uuid(model.id),
            email,
            model.password_hash.clone(),
            role,
            marvel_core::Timestamp {
                created_at: to_chrono(model.created_at),
                updated_at: to_chrono(model.updated_at),
            },
        ))
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<User>, RepositoryError> {
        let row: Option<UserModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("users")
            .filter(col("id").eq(id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_user(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError> {
        let row: Option<UserModel> = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("users")
            .filter(col("email").eq(email))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::model_to_user(&r)?)),
            None => Ok(None),
        }
    }

    async fn save(&self, user: &User) -> Result<User, RepositoryError> {
        let conn = laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        conn.table("users")
            .upsert(
                values! {
                    id: user.id.as_uuid(),
                    email: user.email.as_str().to_string(),
                    password_hash: user.password_hash.clone(),
                    role: user.role.as_str().to_string(),
                    created_at: from_chrono(user.timestamps.created_at),
                    updated_at: from_chrono(user.timestamps.updated_at),
                },
                ["id"],
                values! {
                    email: user.email.as_str().to_string(),
                    password_hash: user.password_hash.clone(),
                    role: user.role.as_str().to_string(),
                    updated_at: from_chrono(user.timestamps.updated_at),
                },
            )
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let row: UserModel = conn
            .table("users")
            .filter(col("id").eq(user.id.as_uuid()))
            .first()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .ok_or_else(|| {
                RepositoryError::Database("failed to retrieve saved user".to_string())
            })?;

        Self::model_to_user(&row)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        laravel::db::connection("default")
            .map_err(|e| RepositoryError::Database(e.to_string()))?
            .table("users")
            .filter(col("id").eq(id.as_uuid()))
            .delete()
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
