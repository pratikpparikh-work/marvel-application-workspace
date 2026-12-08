use std::sync::Arc;

use marvel_application::{
    AppearanceService, AuthService, CharacterService, FavoriteService, PowerService,
    RosterService, TeamService,
};
use marvel_infrastructure::{
    AppConfig, Argon2Hasher, Database, JwtService, MokaCache,
    PostgresAppearanceRepository, PostgresCharacterRepository, PostgresFavoriteRepository,
    PostgresPowerRepository, PostgresRosterRepository, PostgresTeamRepository, PostgresUserRepository,
};

pub async fn setup_test_db() -> Arc<Database> {
    let config = AppConfig::from_env().unwrap_or_default();
    let database = Arc::new(
        Database::new(
            &config.database.url,
            config.database.pool_size,
            config.database.connect_timeout,
        )
        .await
        .expect("Failed to connect to test database"),
    );

    database.health_check().await;
    database
}

pub fn build_test_state(config: AppConfig, database: Arc<Database>) -> super::marvel_api::AppState {
    let db = database.clone();

    let character_repo = Arc::new(PostgresCharacterRepository::new(db.clone()));
    let team_repo = Arc::new(PostgresTeamRepository::new(db.clone()));
    let power_repo = Arc::new(PostgresPowerRepository::new(db.clone()));
    let appearance_repo = Arc::new(PostgresAppearanceRepository::new(db.clone()));
    let user_repo = Arc::new(PostgresUserRepository::new(db.clone()));
    let favorite_repo = Arc::new(PostgresFavoriteRepository::new(db.clone()));
    let roster_repo = Arc::new(PostgresRosterRepository::new(db.clone()));

    let cache = Arc::new(MokaCache::with_default_ttl(config.cache.max_capacity));

    let password_hasher = Arc::new(
        Argon2Hasher::new(
            config.auth.argon2_memory_cost,
            config.auth.argon2_time_cost,
            config.auth.argon2_parallelism,
        )
        .expect("argon2 hasher with configured params should be valid"),
    );

    let token_service = Arc::new(
        JwtService::new(
            &config.auth.jwt_secret,
            config.access_token_expiry(),
            config.refresh_token_expiry(),
        )
        .expect("jwt service with configured secret should be valid"),
    );

    let auth_service = AuthService::new(user_repo, password_hasher, token_service);
    let character_service = CharacterService::new(character_repo.clone());
    let team_service = TeamService::new(team_repo);
    let power_service = PowerService::new(power_repo);
    let appearance_service = AppearanceService::new(appearance_repo);
    let favorite_service = FavoriteService::new(favorite_repo, character_repo.clone());
    let roster_service = RosterService::new(roster_repo, character_repo);

    super::marvel_api::AppState {
        config,
        database,
        cache,
        auth_service,
        character_service,
        team_service,
        power_service,
        appearance_service,
        favorite_service,
        roster_service,
    }
}
