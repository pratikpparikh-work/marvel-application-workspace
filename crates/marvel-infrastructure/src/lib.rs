pub mod auth;
pub mod cache;
pub mod config;
pub mod external;
pub mod persistence;

pub use auth::{
    Argon2Hasher, JwtService, PqcAlgorithm, PqcSigningKeys, PqcTokenService, decode_pem_key,
};
pub use cache::{Cache, DashMapCache, MokaCache};
pub use config::{AppConfig, ExternalApiConfig, ReleasesConfig};
pub use external::{
    FileComicSource, FileMovieCatalog, OmdbClient, OmdbSettings, SuperheroApiClientImpl,
};
pub use persistence::Database;
pub use persistence::models::{
    AppearanceModel, CharacterModel, CharacterPowerModel, CharacterSummaryRow, FavoriteModel,
    PowerModel, RosterCharacterModel, RosterModel, TeamModel, TeamSummaryRow, UserModel,
};
pub use persistence::postgres::{
    PostgresAppearanceRepository, PostgresCharacterRepository, PostgresFavoriteRepository,
    PostgresPowerRepository, PostgresReleaseRepository, PostgresRevokedTokenRepository,
    PostgresRosterRepository, PostgresTeamRepository, PostgresUserRepository,
};
