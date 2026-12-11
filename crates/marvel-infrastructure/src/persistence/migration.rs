use marvel_core::AppResult;

pub struct Migrator;

impl Migrator {
    pub async fn new(_database_url: &str) -> AppResult<Self> {
        Ok(Self)
    }

    pub async fn run_migrations(&self, migrations_dir: &str) -> AppResult<()> {
        let _ = migrations_dir;
        Ok(())
    }

    pub async fn run_migrations_from_path(&self, path: &str) -> AppResult<()> {
        self.run_migrations(path).await
    }

    pub async fn current_version(&self) -> AppResult<Option<String>> {
        Ok(None)
    }
}
