# Configuration Guide

This guide covers all configuration options for the Marvel Character Manager API server.

## Configuration Loading Order

The application uses the `config` crate to load configuration in the following order (later sources override earlier ones):

1. **`config/default.toml`** — Default values for all settings
2. **`config/{env}.toml`** — Environment-specific overrides (e.g., `development.toml`, `production.toml`)
3. **Environment variables** — `MARVEL_` prefixed variables with `__` separator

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
| `MARVEL_SERVER__WORKERS` | `4` (dev: 8, prod: 8) | Number of worker threads |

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
| `MARVEL_CACHE__TYPE` | `moka` | Cache type: `moka` or `dashmap` |
| `MARVEL_CACHE__TTL_SECONDS` | `300` | Cache time-to-live in seconds |
| `MARVEL_CACHE__MAX_CAPACITY` | `10000` | Maximum cache entries |

### Authentication Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_AUTH__PQC_ALGORITHM` | `ml-dsa` | Signing algorithm: `ml-dsa` or `slh-dsa` |
| `MARVEL_AUTH__PQC_USE_KEM` | `false` | Enable ML-KEM-768 key encapsulation |
| `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` | (empty) | PEM-encoded PQC signing private key |
| `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` | (empty) | PEM-encoded PQC signing public key |
| `MARVEL_AUTH__PQC_KEM_PRIVATE_KEY` | (empty) | PEM-encoded PQC KEM private key |
| `MARVEL_AUTH__PQC_KEM_PUBLIC_KEY` | (empty) | PEM-encoded PQC KEM public key |
| `MARVEL_AUTH__JWT_EXPIRY_SECONDS` | `3600` | Access token expiry (1 hour) |
| `MARVEL_AUTH__REFRESH_TOKEN_EXPIRY_SECONDS` | `604800` | Refresh token expiry (7 days) |
| `MARVEL_AUTH__ARGON2_MEMORY_COST` | `65536` | Argon2 memory cost (64 MB) |
| `MARVEL_AUTH__ARGON2_TIME_COST` | `3` | Argon2 time cost (iterations) |
| `MARVEL_AUTH__ARGON2_PARALLELISM` | `4` | Argon2 parallelism (threads) |

**Note**: If no PQC signing keys are configured, the server auto-generates them at startup (ephemeral, lost on restart).

### Rate Limiting

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE` | `60` (dev) / `120` (prod) | Requests per minute per IP |
| `MARVEL_RATE_LIMIT__BURST` | `10` | Burst capacity |

### ACME / TLS (Production)

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ACME__ENABLED` | `false` | Enable ACME/TLS certificate management |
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

### Frontend Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_API_URL` | `http://localhost:8080` | API URL for the frontend |

### General

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ENV` | `development` | Environment: `development`, `production`, `test` |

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

## Environment-Specific Differences

| Setting | Development | Production |
|---------|-------------|------------|
| Server workers | 8 | 8 |
| Database pool size | 20 | 20 |
| JWT expiry | 3600s (1h) | 1800s (30m) |
| Rate limit | 60/min | 120/min |
| ACME/TLS | Disabled | Enabled |
| Log level | debug | info |
| Log format | pretty | json |

## Configuration Validation

On startup, the application validates:
- JWT secret is at least 32 bytes
- Database URL is valid
- Argon2 parameters are valid
- All required configuration sections are present

If validation fails, the application exits with an error.
