use std::sync::Arc;

use marvel_application::{
    AppearanceService, AuthService, CharacterService, FavoriteService, PowerService,
    ReleaseService, RosterService, SyncService, TeamService,
};
use marvel_core::AppResult;
use marvel_infrastructure::{
    AppConfig, Argon2Hasher, Database, MokaCache, PostgresAppearanceRepository,
    PostgresCharacterRepository, PostgresFavoriteRepository, PostgresPowerRepository,
    PostgresReleaseRepository, PostgresRevokedTokenRepository, PostgresRosterRepository,
    PostgresTeamRepository, PostgresUserRepository, PqcAlgorithm, PqcSigningKeys, PqcTokenService,
    SuperheroApiClientImpl, decode_pem_key,
};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub database: Arc<Database>,
    pub cache: Arc<MokaCache>,
    pub auth_service: AuthService,
    pub character_service: CharacterService,
    pub team_service: TeamService,
    pub power_service: PowerService,
    pub appearance_service: AppearanceService,
    pub favorite_service: FavoriteService,
    pub roster_service: RosterService,
    pub sync_service: SyncService,
    pub release_service: ReleaseService,
}

pub async fn build_state(config: AppConfig, database: Arc<Database>) -> AppResult<AppState> {
    let db = database.clone();

    let character_repo = Arc::new(PostgresCharacterRepository::new(db.clone()));
    let team_repo = Arc::new(PostgresTeamRepository::new(db.clone()));
    let power_repo = Arc::new(PostgresPowerRepository::new(db.clone()));
    let appearance_repo = Arc::new(PostgresAppearanceRepository::new(db.clone()));
    let user_repo = Arc::new(PostgresUserRepository::new(db.clone()));
    let favorite_repo = Arc::new(PostgresFavoriteRepository::new(db.clone()));
    let roster_repo = Arc::new(PostgresRosterRepository::new(db.clone()));
    let release_repo = Arc::new(PostgresReleaseRepository::new(db.clone()));

    let cache = Arc::new(MokaCache::with_default_ttl(config.cache.max_capacity));

    let password_hasher = Arc::new(
        Argon2Hasher::new(
            config.auth.argon2_memory_cost,
            config.auth.argon2_time_cost,
            config.auth.argon2_parallelism,
        )
        .expect("argon2 hasher with configured params should be valid"),
    );

    let token_service = {
        use std::str::FromStr;

        let algorithm = PqcAlgorithm::from_str(&config.auth.pqc_algorithm)
            .expect("PQC algorithm parsing is infallible");

        let has_signing_keys = config
            .auth
            .pqc_signing_private_key
            .as_ref()
            .is_some_and(|s| !s.is_empty())
            && config
                .auth
                .pqc_signing_public_key
                .as_ref()
                .is_some_and(|s| !s.is_empty());

        let signing_keys = if has_signing_keys {
            let private_key_bytes =
                decode_pem_key(config.auth.pqc_signing_private_key.as_ref().unwrap())?;
            let kem_key_bytes = config
                .auth
                .pqc_kem_private_key
                .as_ref()
                .filter(|s| !s.is_empty())
                .map(|s| decode_pem_key(s))
                .transpose()?;
            PqcSigningKeys::from_bytes(algorithm, &private_key_bytes, kem_key_bytes.as_deref())?
        } else {
            tracing::info!(
                "No PQC signing keys configured, generating new {} key pair",
                algorithm.algorithm_name()
            );
            PqcSigningKeys::generate(algorithm, config.auth.pqc_use_kem)?
        };

        Arc::new(PqcTokenService::new(
            signing_keys,
            config.access_token_expiry(),
            config.refresh_token_expiry(),
        )?)
    };

    let auth_service = AuthService::new(
        user_repo,
        password_hasher,
        token_service,
        Arc::new(PostgresRevokedTokenRepository::new()),
    );
    let character_service = CharacterService::new(character_repo.clone());
    let team_service = TeamService::new(team_repo);
    let power_service = PowerService::new(power_repo.clone());
    let appearance_service = AppearanceService::new(appearance_repo.clone());
    let favorite_service = FavoriteService::new(favorite_repo, character_repo.clone());
    let roster_service = RosterService::new(roster_repo, character_repo.clone());

    let superhero_api_client = Arc::new(SuperheroApiClientImpl::new(
        config.external.superhero_api_token.clone(),
    ));
    let sync_service = SyncService::new(
        character_repo.clone(),
        power_repo,
        appearance_repo,
        superhero_api_client,
    );

    let release_service = ReleaseService::new(release_repo);

    Ok(AppState {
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
        sync_service,
        release_service,
    })
}
