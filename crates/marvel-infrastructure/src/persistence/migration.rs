use sqlx::postgres::PgPoolOptions;
use sqlx::Pool;
use sqlx::Postgres;

use marvel_core::AppResult;

pub struct Migrator {
    pool: Pool<Postgres>,
}

impl Migrator {
    pub async fn new(database_url: &str) -> AppResult<Self> {
        let pool = PgPoolOptions::new()
            .connect(database_url)
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;
        Ok(Self { pool })
    }

    pub async fn run_migrations(&self, migrations_dir: &str) -> AppResult<()> {
        let migrator = sqlx::migrate::Migrator::new(std::path::Path::new(migrations_dir))
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;
        migrator
            .run(&self.pool)
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;
        Ok(())
    }

    pub async fn run_migrations_from_path(&self, path: &str) -> AppResult<()> {
        let migrator = sqlx::migrate::Migrator::new(std::path::Path::new(path))
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;
        migrator
            .run(&self.pool)
            .await
            .map_err(|e| marvel_core::AppError::database(e.to_string()))?;
        Ok(())
    }

    pub async fn current_version(&self) -> AppResult<Option<String>> {
        let row: (Option<String>,) =
            sqlx::query_as("SELECT version FROM _sqlx_migrations ORDER BY version DESC LIMIT 1")
                .fetch_optional(&self.pool)
                .await
                .map_err(|e| marvel_core::AppError::database(e.to_string()))?
                .unwrap_or((None,));

        Ok(row.0)
    }
}
