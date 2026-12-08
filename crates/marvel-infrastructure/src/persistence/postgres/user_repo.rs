use std::sync::Arc;

use async_trait::async_trait;
use sqlx::Row;

use marvel_application::{RepositoryError, UserRepository};
use marvel_core::Id;
use marvel_domain::enums::Role;
use marvel_domain::value_objects::Email;
use marvel_domain::User;

use crate::persistence::postgres::Database;

pub struct PostgresUserRepository {
    pool: Arc<Database>,
}

impl PostgresUserRepository {
    pub fn new(pool: Arc<Database>) -> Self {
        Self { pool }
    }

    fn row_to_user(row: &sqlx::postgres::PgRow) -> Result<User, RepositoryError> {
        let id: uuid::Uuid = row
            .try_get("id")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let email_str: String = row
            .try_get("email")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let password_hash: String = row
            .try_get("password_hash")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let role_str: String = row
            .try_get("role")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let created_at: chrono::DateTime<chrono::Utc> = row
            .try_get("created_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        let updated_at: chrono::DateTime<chrono::Utc> = row
            .try_get("updated_at")
            .map_err(|e| RepositoryError::Database(e.to_string()))?;

        let email = Email::new(email_str).map_err(RepositoryError::Database)?;
        let role: Role = role_str.parse().map_err(RepositoryError::Database)?;

        Ok(User::with_id(
            Id::from_uuid(id),
            email,
            password_hash,
            role,
            marvel_core::Timestamp {
                created_at,
                updated_at,
            },
        ))
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn find_by_id(&self, id: &Id) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, email, password_hash, role, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
        )
        .bind(id.as_uuid())
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::row_to_user(&r)?)),
            None => Ok(None),
        }
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query(
            r#"
            SELECT id, email, password_hash, role, created_at, updated_at
            FROM users
            WHERE email = $1
            "#,
        )
        .bind(email)
        .fetch_optional(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        match row {
            Some(r) => Ok(Some(Self::row_to_user(&r)?)),
            None => Ok(None),
        }
    }

    async fn save(&self, user: &User) -> Result<User, RepositoryError> {
        let saved = sqlx::query(
            r#"
            INSERT INTO users (id, email, password_hash, role, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (id) DO UPDATE SET
                email = EXCLUDED.email,
                password_hash = EXCLUDED.password_hash,
                role = EXCLUDED.role,
                updated_at = EXCLUDED.updated_at
            RETURNING id, email, password_hash, role, created_at, updated_at
            "#,
        )
        .bind(user.id.as_uuid())
        .bind(user.email.as_str())
        .bind(&user.password_hash)
        .bind(user.role.as_str())
        .bind(user.timestamps.created_at)
        .bind(user.timestamps.updated_at)
        .fetch_one(self.pool.pool())
        .await
        .map_err(|e| RepositoryError::Database(e.to_string()))?;

        Self::row_to_user(&saved)
    }

    async fn delete(&self, id: &Id) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id.as_uuid())
            .execute(self.pool.pool())
            .await
            .map_err(|e| RepositoryError::Database(e.to_string()))?;
        Ok(())
    }
}
