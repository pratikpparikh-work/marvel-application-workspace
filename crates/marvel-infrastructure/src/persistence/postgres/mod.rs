pub mod appearance_repo;
pub mod character_repo;
pub mod favorite_repo;
pub mod power_repo;
pub mod roster_repo;
pub mod team_repo;
pub mod user_repo;

pub use appearance_repo::PostgresAppearanceRepository;
pub use character_repo::PostgresCharacterRepository;
pub use favorite_repo::PostgresFavoriteRepository;
pub use power_repo::PostgresPowerRepository;
pub use roster_repo::PostgresRosterRepository;
pub use team_repo::PostgresTeamRepository;
pub use user_repo::PostgresUserRepository;

use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::time::Duration;

use marvel_core::AppResult;

pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn new(database_url: &str, pool_size: u32, connect_timeout: u64) -> AppResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(pool_size)
            .acquire_timeout(Duration::from_secs(connect_timeout))
            .connect(database_url)
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn health_check(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.pool).await.is_ok()
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }
}
