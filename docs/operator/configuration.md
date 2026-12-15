# Configuration Guide

This guide covers all configuration options for the Marvel Character Manager API server.

## Configuration Loading Order

The application uses the `config` crate to load configuration in the following order (later sources override earlier ones):

1. **`config/default.toml`** — Default values for all settings
2. **`config/{env}.toml`** — Environment-specific overrides (e.g., `development.toml`, `production.toml`)
3. **Environment variables** — `MARVEL_` prefixed variables with `__` separator
4. **Plain overrides** — `DATABASE_URL`, `JWT_SECRET` and `SUPERHERO_API_TOKEN`, if set, replace `database.url`, `auth.jwt_secret` and `external.superhero_api_token`

A `.env` file in the working directory is loaded first (via `dotenvy`), so its variables count as environment variables.

The Laravel-Rust framework has its own settings (`APP_*`, see [Framework Settings](#framework-settings-laravel-rust)). `marvel-api` copies `server.host`, `server.port` and the database settings into the framework at startup.

> **Settings that are loaded but not applied yet:** `server.workers`, `cache.type`, `cache.ttl_seconds`, `rate_limit.*`, `acme.*` and `auth.jwt_secret`. They are listed below for completeness and marked *not applied*.

### Environment Selection

The environment is determined by the `MARVEL_ENV` variable:

```bash
MARVEL_ENV=development  # Uses config/development.toml
MARVEL_ENV=production   # Uses config/production.toml
MARVEL_ENV=test         # Uses config/test.toml
```

Default: `development`

### Config Directory

The config directory can be customized:

```bash
MARVEL_CONFIG_DIR=/opt/marvel/config
```

Default: `./config`

## Environment Variables

All environment variables use the `MARVEL_` prefix with `__` as the separator between sections.

### Server Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_SERVER__HOST` | `0.0.0.0` | Server bind address |
| `MARVEL_SERVER__PORT` | `8080` | Server port |
| `MARVEL_SERVER__WORKERS` | `4` (dev: 8, prod: 8) | *Not applied*: not passed to the framework |

### Database Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_DATABASE__URL` | `postgres://marvel:marvel@localhost/marvel` | PostgreSQL connection URL |
| `MARVEL_DATABASE__POOL_SIZE` | `10` (dev: 20, prod: 20) | Connection pool size |
| `MARVEL_DATABASE__CONNECT_TIMEOUT` | `30` | Connection timeout in seconds |

**Special Override**: `DATABASE_URL` overrides `MARVEL_DATABASE__URL` if set.

### Cache Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_CACHE__TYPE` | `moka` | *Not applied*: Moka is always used |
| `MARVEL_CACHE__TTL_SECONDS` | `300` | *Not applied*: the cache uses its built-in default TTL |
| `MARVEL_CACHE__MAX_CAPACITY` | `10000` | Maximum cache entries |

The cache is constructed but no service uses it yet; see [Caching](../architecture/caching.md).

### Authentication Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_AUTH__PQC_ALGORITHM` | `ml-dsa` | Signing algorithm: `ml-dsa` or `slh-dsa` |
| `MARVEL_AUTH__PQC_USE_KEM` | `false` | Enable ML-KEM-768 key encapsulation |
| `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` | (empty) | PEM-encoded PQC signing private key |
| `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` | (empty) | PEM-encoded PQC signing public key |
| `MARVEL_AUTH__PQC_KEM_PRIVATE_KEY` | (empty) | PEM-encoded PQC KEM private key |
| `MARVEL_AUTH__PQC_KEM_PUBLIC_KEY` | (empty) | PEM-encoded PQC KEM public key |
| `MARVEL_AUTH__JWT_EXPIRY_SECONDS` | `3600` | Access token expiry (1 hour). Despite the name, it applies to the PQC access tokens |
| `MARVEL_AUTH__JWT_SECRET` / `JWT_SECRET` | placeholder | *Not applied*: tokens are PQC-signed; kept for compatibility |
| `MARVEL_AUTH__REFRESH_TOKEN_EXPIRY_SECONDS` | `604800` | Refresh token expiry (7 days) |
| `MARVEL_AUTH__ARGON2_MEMORY_COST` | `65536` | Argon2 memory cost (64 MB) |
| `MARVEL_AUTH__ARGON2_TIME_COST` | `3` | Argon2 time cost (iterations) |
| `MARVEL_AUTH__ARGON2_PARALLELISM` | `4` | Argon2 parallelism (threads) |

**Note**: If no PQC signing keys are configured, the server auto-generates them at startup (ephemeral, lost on restart).

### Rate Limiting

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE` | `60` (dev) / `120` (prod) | *Not applied*: the limiter is fixed at 60 |
| `MARVEL_RATE_LIMIT__BURST` | `10` | *Not applied*: the limiter is fixed at 10 |

### ACME / TLS (Production)

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ACME__ENABLED` | `false` | *Not applied*: ACME isn't implemented; terminate TLS at a reverse proxy |
| `MARVEL_ACME__DOMAINS` | `api.marvel-app.example.com` | TLS certificate domains |
| `MARVEL_ACME__CACHE_DIR` | `./acme-cache` | ACME cache directory |

### Logging

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_LOGGING__LEVEL` | `info` (dev: `debug`, prod: `info`) | Log level: `debug`, `info`, `warn`, `error` |
| `MARVEL_LOGGING__FORMAT` | `json` (dev: `pretty`) | Log format: `json` or `pretty` |

### External API Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_EXTERNAL__SUPERHERO_API_TOKEN` | (empty) | SuperheroAPI access token for character sync |
| `SUPERHERO_API_TOKEN` | (unset) | Plain override for the same token |

| `MARVEL_EXTERNAL__OMDB_API_KEY` | (empty) | OMDb key for movie enrichment. Empty: enrichment is skipped, seed data still shows |
| `MARVEL_EXTERNAL__OMDB_BASE_URL` | `https://www.omdbapi.com/` | OMDb endpoint (tests point it at a mock server) |
| `MARVEL_EXTERNAL__COMIC_SOURCE` | `file` | `file` reads JSON from the comics folder; `none` turns comic import off. `metron` and `marvel` are not built yet and fall back to `file` with a warning (see [ADR 0010](../architecture-decisions/0010-release-data-sources.md)) |

Never commit a real token or key to `.env.example` or `docker-compose.yml`; pass it through the environment or an untracked `.env`. In Docker, put `OMDB_API_KEY=` and `SUPERHERO_API_TOKEN=` in `installer/docker/.env` (git-ignored); the compose file passes them through.

### Release Calendar

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RELEASES__ENABLED` | `true` | Kill switch. `false` makes every release route return 404 and hides **Releases** in the web app |
| `MARVEL_RELEASES__MOVIES_FILE` | `data/releases/movies.toml` | Curated film list (`/app/data/releases/movies.toml` in Docker) |
| `MARVEL_RELEASES__COMICS_DIR` | `data/releases/comics` | Folder of comic JSON files for the file source |
| `MARVEL_RELEASES__OMDB_DAILY_BUDGET` | `900` | OMDb calls allowed per day across all syncs (free tier is 1,000) |
| `MARVEL_RELEASES__REQUEST_TIMEOUT_SECONDS` | `10` | OMDb request timeout |
| `MARVEL_RELEASES__MAX_RETRIES` | `3` | Retries on network errors and 5xx only |
| `MARVEL_RELEASES__CIRCUIT_BREAKER_THRESHOLD` | `5` | Consecutive OMDb failures before the run stops calling it |
| `MARVEL_RELEASES__ENRICH_MAX_AGE_HOURS` | `24` | A film is re-enriched at most once in this many hours (unless `--force`) |
| `MARVEL_RELEASES__STALE_AFTER_DAYS` | `30` | Releases missing from their source this long are flagged `stale` (never deleted) |
| `MARVEL_RELEASES__WINDOW_WEEKS_BACK` / `_AHEAD` | `8` / `26` | Default comic import window |

### Framework Settings (Laravel-Rust)

Read by the Laravel-Rust framework itself. The `[laravel]` section in the TOML files mirrors them.

| Variable | Default | Description |
|----------|---------|-------------|
| `APP_KEY` | placeholder in `.env.example` | Application encryption key (`base64:` prefix). Generate one with `marvel-api key:generate`; replacing it later invalidates data the framework encrypted |
| `APP_URL` | `http://localhost:8080` | Public base URL of the API |
| `APP_HOST` | `0.0.0.0` | Framework bind address |
| `APP_PORT` | `8080` | Framework port |
| `DATABASE_URL` | (unset) | Overrides `MARVEL_DATABASE__URL`; set in Docker Compose |

### Frontend Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_API_URL` | `http://localhost:8080` | API URL for the frontend. **Read at compile time** (`option_env!`): set it when running `dx serve`/`dx bundle` or building the frontend image. Setting it on a running container has no effect |

### General

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ENV` | `development` | Environment: `development`, `production`, `test` |
| `MARVEL_CONFIG_DIR` | `./config` | Directory holding the TOML files |

## Configuration Files

### `config/default.toml`

Contains default values for all settings. This file is always loaded first.

### `config/development.toml`

Development-specific overrides:
- Workers: 8
- Pool size: 20
- Log level: debug
- Log format: pretty

### `config/production.toml`

Production-specific overrides:
- Workers: 8
- Pool size: 20
- JWT expiry: 1800 seconds (30 minutes)
- Rate limit: 120 requests per minute
- ACME/TLS: enabled
- Log level: info
- Log format: json

### `config/test.toml`

Test-specific configuration:
- Port: 0 (random for isolation)
- Database: `marvel_test`
- Pool size: 5
- JWT secret: test-specific
- Log level: error

### `config/default.toml` (External API)

Contains the `[external]` section with:
- `superhero_api_token` — SuperheroAPI access token (empty by default, set via env var)
- `omdb_api_key`, `omdb_base_url`, `comic_source` — release calendar sources

and the `[releases]` section with the settings in the table above.

## Environment-Specific Differences

| Setting | Development | Production |
|---------|-------------|------------|
| Server workers | 8 | 8 |
| Database pool size | 20 | 20 |
| JWT expiry | 3600s (1h) | 1800s (30m) |
| Rate limit (configured) | 60/min | 120/min (not applied; effective limit is 60 + 10 everywhere) |
| ACME/TLS (configured) | Disabled | Enabled (not implemented) |
| Log level | debug | info |
| Log format | pretty | json |

## Configuration Validation

On startup:
- The TOML files and environment must deserialize into `AppConfig`; otherwise `marvel-api` prints `Failed to load config` and exits
- Argon2 parameters must be valid, or startup panics when the hasher is built
- PEM-encoded PQC keys, if given, must decode; if none are given, a new key pair is generated (tokens then don't survive a restart)
- The database connection is checked once the app boots; a failure is logged as `Database health check failed`

There is no check on the JWT secret length, since the secret isn't used.
