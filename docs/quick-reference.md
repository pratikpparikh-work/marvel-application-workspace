# Quick Reference

A cheat sheet for common operations, commands, environment variables, and API endpoints.

## Justfile Commands

### Build & Check
| Command | Description |
|---------|-------------|
| `just build` | Build all crates (debug) |
| `just release` | Build all crates (release) |
| `just check` | Check all crates compile |
| `just check-all` | Check with all features |

### Test & Lint
| Command | Description |
|---------|-------------|
| `just test` | Run all tests |
| `just test-core` | Run core crate tests |
| `just test-domain` | Run domain crate tests |
| `just test-application` | Run application crate tests |
| `just test-infrastructure` | Run infrastructure crate tests |
| `just test-api` | Run API crate tests |
| `just clippy` | Run clippy with warnings as errors |
| `just clippy-all` | Run clippy with all features |
| `just fmt` | Format all code |
| `just fmt-check` | Check formatting |
| `just ci` | Run fmt-check, clippy, test |

### Development
| Command | Description |
|---------|-------------|
| `just dev-api` | Start API server |
| `just dev-api-watch` | Start API server with auto-reload |
| `just dev-app` | Start desktop frontend (`dx serve --platform desktop`) |
| `just dev-app-web` | Start web frontend on http://localhost:3000 |
| `just dev` | Start both API and desktop frontend |

### CLI
| Command | Description |
|---------|-------------|
| `just cli-build` | Build the CLI tool |
| `just cli` | Run the CLI tool |
| `just cli-watch` | Run CLI with auto-reload (requires cargo-watch) |

### Database
| Command | Description |
|---------|-------------|
| `just migrate` | Run database migrations |
| `just migrate-test` | Run migrations in test database |
| `just migrate-status` | Show migration status (migrations only run forward) |
| `just migrate-create name="name"` | Create new migration |
| `just migrate-reset` | Drop and re-run all migrations (destructive) |
| `just route-list` | List all registered API routes |

### Docker
| Command | Description |
|---------|-------------|
| `just db-up` | Start only PostgreSQL via Docker Compose (for local dev) |
| `just docker-up` | Start the full stack: PostgreSQL, API (8080, migrates on start), frontend (8081) |
| `just docker-down` | Stop Docker Compose services |
| `just docker-build` | Build Docker image |

### Installation
| Command | Description |
|---------|-------------|
| `just install` | Install binaries to /usr/local/bin |
| `just uninstall` | Remove installed binaries |

## Environment Variables

### Server
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_SERVER__HOST` | `0.0.0.0` | Server bind address |
| `MARVEL_SERVER__PORT` | `8080` | Server port |
| `MARVEL_SERVER__WORKERS` | `4` | Not applied yet |

### Database
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_DATABASE__URL` | `postgres://marvel:marvel@localhost/marvel` | Database URL |
| `MARVEL_DATABASE__POOL_SIZE` | `10` | Connection pool size (dev/prod: 20) |
| `MARVEL_DATABASE__CONNECT_TIMEOUT` | `30` | Connection timeout (seconds) |
| `DATABASE_URL` | — | Overrides `MARVEL_DATABASE__URL` |

### Cache
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_CACHE__TYPE` | `moka` | Not applied yet (always Moka) |
| `MARVEL_CACHE__TTL_SECONDS` | `300` | Not applied yet |
| `MARVEL_CACHE__MAX_CAPACITY` | `10000` | Max cache entries |

### Authentication
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_AUTH__PQC_ALGORITHM` | `ml-dsa` | Signing algorithm: `ml-dsa` or `slh-dsa` |
| `MARVEL_AUTH__PQC_USE_KEM` | `false` | Enable ML-KEM-768 key encapsulation |
| `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` | (empty) | PEM-encoded PQC signing private key |
| `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` | (empty) | PEM-encoded PQC signing public key |
| `MARVEL_AUTH__PQC_KEM_PRIVATE_KEY` | (empty) | PEM-encoded PQC KEM private key |
| `MARVEL_AUTH__PQC_KEM_PUBLIC_KEY` | (empty) | PEM-encoded PQC KEM public key |
| `MARVEL_AUTH__JWT_EXPIRY_SECONDS` | `3600` | Access token expiry (1 hour; applies to PQC tokens) |
| `MARVEL_AUTH__REFRESH_TOKEN_EXPIRY_SECONDS` | `604800` | Refresh token expiry (7 days) |
| `MARVEL_AUTH__ARGON2_MEMORY_COST` | `65536` | Argon2 memory cost (64 MB) |
| `MARVEL_AUTH__ARGON2_TIME_COST` | `3` | Argon2 time cost |
| `MARVEL_AUTH__ARGON2_PARALLELISM` | `4` | Argon2 parallelism |

### Rate Limiting
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE` | `60` | Not applied yet (fixed at 60) |
| `MARVEL_RATE_LIMIT__BURST` | `10` | Not applied yet (fixed at 10) |

### ACME / TLS (not implemented; use a reverse proxy)
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ACME__ENABLED` | `false` | Not applied |
| `MARVEL_ACME__DOMAINS` | `api.marvel-app.example.com` | Not applied |
| `MARVEL_ACME__CACHE_DIR` | `./acme-cache` | Not applied |

### Logging
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_LOGGING__LEVEL` | `info` | Log level (dev: debug, prod: info) |
| `MARVEL_LOGGING__FORMAT` | `json` | Log format: `json` or `pretty` |

### Frontend
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_API_URL` | `http://localhost:8080` | API URL for frontend (compile time) |

### General
| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_ENV` | `development` | Environment: development, production, test |
| `MARVEL_CONFIG_DIR` | `./config` | Config file directory |

### Framework and Plain Overrides
| Variable | Default | Description |
|----------|---------|-------------|
| `APP_KEY` | placeholder | Laravel-Rust application key (`marvel-api key:generate`) |
| `APP_URL` / `APP_HOST` / `APP_PORT` | `http://localhost:8080` / `0.0.0.0` / `8080` | Laravel-Rust app settings |
| `SUPERHERO_API_TOKEN` | — | Overrides `MARVEL_EXTERNAL__SUPERHERO_API_TOKEN` |
| `JWT_SECRET` | — | Overrides `MARVEL_AUTH__JWT_SECRET` (unused by PQC tokens) |

## API Endpoints

All endpoints are under `http://{host}:{port}/api/v1`.

### Health
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/health` | No | Health check |

### Authentication
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| POST | `/auth/register` | No | Register new user |
| POST | `/auth/login` | No | Login, get tokens |
| POST | `/auth/refresh` | No | Refresh access token |
| POST | `/auth/logout` | Yes | Logout / revoke token |

### Characters
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/characters` | Yes | List characters (with filters) |
| GET | `/characters/{id}` | Yes | Get character by ID |
| PUT | `/characters/{id}` | Yes | Update character |
| DELETE | `/characters/{id}` | Yes | Delete character |
| GET | `/characters/{id}/powers` | Yes | Get character's powers |

### Teams
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/teams` | Yes | List teams |
| POST | `/teams` | Yes | Create team |
| GET | `/teams/{id}` | Yes | Get team by ID |
| PUT | `/teams/{id}` | Yes | Update team |
| DELETE | `/teams/{id}` | Yes | Delete team |

### Powers
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/powers` | Yes | List powers (with category filter) |
| POST | `/powers` | Yes | Create power |
| GET | `/powers/{id}` | Yes | Get power by ID |
| PUT | `/powers/{id}` | Yes | Update power |
| DELETE | `/powers/{id}` | Yes | Delete power |

### Appearances
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/characters/{character_id}/appearances` | Yes | List appearances for character |
| POST | `/characters/{character_id}/appearances` | Yes | Create appearance |
| GET | `/appearances/{id}` | Yes | Get appearance by ID |
| PUT | `/appearances/{id}` | Yes | Update appearance |
| DELETE | `/appearances/{id}` | Yes | Delete appearance |

### Favorites
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/favorites` | Yes | List user's favorite characters |
| POST | `/favorites/{character_id}` | Yes | Add character to favorites |
| DELETE | `/favorites/{character_id}` | Yes | Remove from favorites |

### Rosters
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/rosters` | Yes | List user's rosters |
| POST | `/rosters` | Yes | Create roster |
| GET | `/rosters/{id}` | Yes | Get roster by ID |
| PUT | `/rosters/{id}` | Yes | Update roster |
| DELETE | `/rosters/{id}` | Yes | Delete roster |
| POST | `/rosters/{id}/characters` | Yes | Add character to roster |
| DELETE | `/rosters/{id}/characters/{character_id}` | Yes | Remove character from roster |

### Sync (External API)
| Method | Endpoint | Auth | Description |
|--------|----------|------|-------------|
| GET | `/sync/id/{id}` | Yes | Sync a character from SuperheroAPI by API ID |
| GET | `/sync/search?q={query}` | Yes | Search and sync characters from SuperheroAPI |

## Default Credentials

| Email | Password | Role |
|-------|----------|------|
| `admin@marvel-app.example.com` | (seeded hash - contact admin) | Admin |

## Common Commands

```bash
# Start everything locally
just db-up && just migrate && just dev-api &
just dev-app-web   # http://localhost:3000

# Run all checks
just ci

# Create and apply a migration
just migrate-create name="add_new_column"
# Edit the generated .rs file (move it into migrations/ if the generator put it elsewhere)
just migrate

# Rebuild after changes
just release
just install
systemctl restart marvel-api
```
