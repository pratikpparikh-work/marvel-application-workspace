use std::sync::Arc;

use marvel_application::ComicReleaseSource;
use marvel_application::{
    AppearanceService, AuthService, CharacterService, FavoriteService, PowerService,
    ReleaseService, RosterService, SyncService, TeamService,
};
use marvel_application::{MovieMetadataClient, ReleaseSyncService, ReleaseSyncSettings};
use marvel_core::AppResult;
use marvel_infrastructure::{
    AppConfig, Argon2Hasher, Database, MokaCache, PostgresAppearanceRepository,
    PostgresCharacterRepository, PostgresFavoriteRepository, PostgresPowerRepository,
    PostgresReleaseRepository, PostgresRevokedTokenRepository, PostgresRosterRepository,
    PostgresTeamRepository, PostgresUserRepository, PqcAlgorithm, PqcSigningKeys, PqcTokenService,
    SuperheroApiClientImpl, decode_pem_key,
};
use marvel_infrastructure::{FileComicSource, FileMovieCatalog, OmdbClient, OmdbSettings};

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
    pub release_sync_service: ReleaseSyncService,
}

pub fn build_release_sync(
    config: &AppConfig,
    repo: Arc<dyn marvel_application::ReleaseRepository>,
    metadata: Option<Arc<dyn MovieMetadataClient>>,
) -> ReleaseSyncService {
    let releases = &config.releases;
    let catalog = Arc::new(FileMovieCatalog::new(releases.movies_file.clone()));
    let settings = ReleaseSyncSettings {
        enrich_max_age: chrono::Duration::hours(releases.enrich_max_age_hours.max(0)),
        window_back: chrono::Duration::weeks(releases.window_weeks_back.max(0)),
        window_ahead: chrono::Duration::weeks(releases.window_weeks_ahead.max(0)),
        omdb_daily_budget: u64::from(releases.omdb_daily_budget),
        circuit_breaker_threshold: releases.circuit_breaker_threshold,
        stale_after: chrono::Duration::days(releases.stale_after_days.max(1)),
        abandon_run_after: chrono::Duration::hours(2),
    };
    ReleaseSyncService::new(
        repo,
        catalog,
        metadata,
        build_comic_source(config),
        settings,
    )
}

pub fn build_comic_source(config: &AppConfig) -> Option<Arc<dyn ComicReleaseSource>> {
    let dir = config.releases.comics_dir.clone();
    match config
        .external
        .comic_source
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "file" | "" => {}
        "none" | "off" => return None,
        other @ ("metron" | "marvel") => tracing::warn!(
            "comic_source '{}' is not available yet (see ADR 0010); using the file import from {}",
            other,
            dir
        ),
        other => tracing::warn!(
            "unknown comic_source '{}'; using the file import from {}",
            other,
            dir
        ),
    }
    Some(Arc::new(FileComicSource::new(dir)))
}

pub fn build_omdb_client(config: &AppConfig) -> Option<Arc<dyn MovieMetadataClient>> {
    if !config.external.omdb_configured() {
        tracing::warn!("MARVEL_EXTERNAL__OMDB_API_KEY is not set; movie enrichment is disabled");
        return None;
    }
    Some(Arc::new(OmdbClient::new(OmdbSettings {
        base_url: config.external.omdb_base_url.clone(),
        api_key: config.external.omdb_api_key.trim().to_string(),
        timeout: std::time::Duration::from_secs(config.releases.request_timeout_seconds.max(1)),
        max_retries: config.releases.max_retries,
        backoff_base: std::time::Duration::from_secs(1),
    })))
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
    let release_repo: Arc<dyn marvel_application::ReleaseRepository> =
        Arc::new(PostgresReleaseRepository::new(db.clone()));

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
    let release_sync_service =
        build_release_sync(&config, release_repo.clone(), build_omdb_client(&config));
    let sync_service = SyncService::new(
        character_repo.clone(),
        power_repo,
        appearance_repo,
        superhero_api_client,
    )
    .with_release_sync(release_sync_service.clone());

    let release_service = ReleaseService::new(release_repo.clone());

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
        release_sync_service,
    })
}
