use std::time::Duration;

use serde::{Deserialize, Serialize};

use marvel_core::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub cache: CacheConfig,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub rate_limit: RateLimitConfig,
    #[serde(default)]
    pub acme: AcmeConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub external: ExternalApiConfig,
    #[serde(default)]
    pub releases: ReleasesConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            workers: 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: u32,
    pub connect_timeout: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: "postgres://marvel:marvel@localhost/marvel".to_string(),
            pool_size: 10,
            connect_timeout: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    #[serde(default = "default_cache_type")]
    pub r#type: String,
    pub ttl_seconds: u64,
    pub max_capacity: u64,
    pub redis_url: Option<String>,
}

fn default_cache_type() -> String {
    "moka".to_string()
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            r#type: "moka".to_string(),
            ttl_seconds: 300,
            max_capacity: 10000,
            redis_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_expiry_seconds: u64,
    pub refresh_token_expiry_seconds: u64,
    pub argon2_memory_cost: u32,
    pub argon2_time_cost: u32,
    pub argon2_parallelism: u32,
    #[serde(default = "default_pqc_algorithm")]
    pub pqc_algorithm: String,
    #[serde(default)]
    pub pqc_use_kem: bool,
    #[serde(default)]
    pub pqc_signing_public_key: Option<String>,
    #[serde(default)]
    pub pqc_signing_private_key: Option<String>,
    #[serde(default)]
    pub pqc_kem_public_key: Option<String>,
    #[serde(default)]
    pub pqc_kem_private_key: Option<String>,
}

fn default_pqc_algorithm() -> String {
    "ml-dsa".to_string()
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            jwt_secret: "change-this-to-a-secure-random-string-at-least-32-bytes".to_string(),
            jwt_expiry_seconds: 3600,
            refresh_token_expiry_seconds: 604800,
            argon2_memory_cost: 65536,
            argon2_time_cost: 3,
            argon2_parallelism: 4,
            pqc_algorithm: "ml-dsa".to_string(),
            pqc_use_kem: false,
            pqc_signing_public_key: None,
            pqc_signing_private_key: None,
            pqc_kem_public_key: None,
            pqc_kem_private_key: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    pub requests_per_minute: u64,
    pub burst: u64,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            requests_per_minute: 60,
            burst: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcmeConfig {
    pub enabled: bool,
    pub domains: Vec<String>,
    pub cache_dir: String,
}

impl Default for AcmeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            domains: vec!["api.marvel-app.example.com".to_string()],
            cache_dir: "./acme-cache".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "json".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalApiConfig {
    #[serde(default)]
    pub superhero_api_token: String,
    #[serde(default)]
    pub omdb_api_key: String,
    #[serde(default = "default_omdb_base_url")]
    pub omdb_base_url: String,
    #[serde(default = "default_comic_source")]
    pub comic_source: String,
}

fn default_omdb_base_url() -> String {
    "https://www.omdbapi.com/".to_string()
}

fn default_comic_source() -> String {
    "file".to_string()
}

impl Default for ExternalApiConfig {
    fn default() -> Self {
        Self {
            superhero_api_token: String::new(),
            omdb_api_key: String::new(),
            omdb_base_url: default_omdb_base_url(),
            comic_source: default_comic_source(),
        }
    }
}

impl ExternalApiConfig {
    pub fn omdb_configured(&self) -> bool {
        !self.omdb_api_key.trim().is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReleasesConfig {
    pub enabled: bool,
    pub movies_file: String,
    pub comics_dir: String,
    pub omdb_daily_budget: u32,
    pub request_timeout_seconds: u64,
    pub max_retries: u32,
    pub circuit_breaker_threshold: u32,
    pub enrich_max_age_hours: i64,
    pub stale_after_days: i64,
    pub window_weeks_back: i64,
    pub window_weeks_ahead: i64,
}

impl Default for ReleasesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            movies_file: "data/releases/movies.toml".to_string(),
            comics_dir: "data/releases/comics".to_string(),
            omdb_daily_budget: 900,
            request_timeout_seconds: 10,
            max_retries: 3,
            circuit_breaker_threshold: 5,
            enrich_max_age_hours: 24,
            stale_after_days: 30,
            window_weeks_back: 8,
            window_weeks_ahead: 26,
        }
    }
}

fn env_source() -> config::Environment {
    config::Environment::with_prefix("MARVEL")
        .prefix_separator("_")
        .separator("__")
}

impl AppConfig {
    pub fn load(env: &str, config_dir: &str) -> AppResult<Self> {
        let builder = config::Config::builder()
            .add_source(config::File::with_name(&format!("{}/default", config_dir)).required(false))
            .add_source(config::File::with_name(&format!("{}/{}", config_dir, env)).required(false))
            .add_source(env_source());

        let config = builder
            .build()
            .map_err(|e| marvel_core::AppError::internal(format!("config error: {}", e)))?;

        let app_config: AppConfig = config.try_deserialize().map_err(|e| {
            marvel_core::AppError::internal(format!("config deserialize error: {}", e))
        })?;

        Ok(app_config)
    }

    pub fn from_env() -> AppResult<Self> {
        dotenvy::dotenv().ok();
        let env = std::env::var("MARVEL_ENV").unwrap_or_else(|_| "development".to_string());
        let config_dir =
            std::env::var("MARVEL_CONFIG_DIR").unwrap_or_else(|_| "./config".to_string());
        let mut config = Self::load(&env, &config_dir)?;
        if let Ok(url) = std::env::var("DATABASE_URL") {
            config.database.url = url;
        }
        if let Ok(secret) = std::env::var("JWT_SECRET") {
            config.auth.jwt_secret = secret;
        }
        if let Ok(token) = std::env::var("SUPERHERO_API_TOKEN") {
            config.external.superhero_api_token = token;
        }
        Ok(config)
    }

    pub fn cache_ttl(&self) -> Duration {
        Duration::from_secs(self.cache.ttl_seconds)
    }

    pub fn access_token_expiry(&self) -> Duration {
        Duration::from_secs(self.auth.jwt_expiry_seconds)
    }

    pub fn refresh_token_expiry(&self) -> Duration {
        Duration::from_secs(self.auth.refresh_token_expiry_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_env_vars_use_single_underscore_after_prefix() {
        let vars = std::collections::HashMap::from([
            (
                "MARVEL_RELEASES__OMDB_DAILY_BUDGET".to_string(),
                "123".to_string(),
            ),
            (
                "MARVEL_EXTERNAL__OMDB_API_KEY".to_string(),
                "fake-key".to_string(),
            ),
        ]);
        let config = config::Config::builder()
            .add_source(env_source().source(Some(vars)))
            .build()
            .unwrap();
        assert_eq!(config.get_int("releases.omdb_daily_budget").unwrap(), 123);
        assert_eq!(
            config.get_string("external.omdb_api_key").unwrap(),
            "fake-key"
        );
    }
}
