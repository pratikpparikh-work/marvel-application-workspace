pub mod appearance_repo;
pub mod character_repo;
pub mod favorite_repo;
pub mod power_repo;
pub mod release_repo;
pub mod revoked_token_repo;
pub mod roster_repo;
pub mod team_repo;
pub mod user_repo;

pub use appearance_repo::PostgresAppearanceRepository;
pub use character_repo::PostgresCharacterRepository;
pub use favorite_repo::PostgresFavoriteRepository;
pub use power_repo::PostgresPowerRepository;
pub use release_repo::PostgresReleaseRepository;
pub use revoked_token_repo::PostgresRevokedTokenRepository;
pub use roster_repo::PostgresRosterRepository;
pub use team_repo::PostgresTeamRepository;
pub use user_repo::PostgresUserRepository;

use marvel_core::AppResult;

pub struct Database {}

impl Database {
    pub async fn new(
        _database_url: &str,
        _pool_size: u32,
        _connect_timeout: u64,
    ) -> AppResult<Self> {
        Ok(Self {})
    }

    pub fn pool(&self) -> laravel::db::Connection {
        laravel::db::connection("default").expect("database connection should be configured")
    }

    pub async fn health_check(&self) -> bool {
        laravel::db::connection("default")
            .expect("database connection should be configured")
            .table("users")
            .limit(1)
            .exists()
            .await
            .is_ok()
    }

    pub async fn close(&self) {}
}
