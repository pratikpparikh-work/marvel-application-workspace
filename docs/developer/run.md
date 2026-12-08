# Running the Application Locally

This guide covers how to start the API server and frontend for local development.

## Starting the API Server

```bash
just dev-api
```

This starts the Salvo API server with the following defaults:
- Host: `0.0.0.0`
- Port: `8080`
- Environment: `development`
- Config directory: `./config`
- Migrations directory: `./migrations`

### With Auto-Reload

```bash
just dev-api-watch
```

This uses `cargo-watch` to automatically restart the server when source files change.

### With CLI Arguments

The API server accepts CLI arguments that override config:

```bash
cargo run -p marvel-api -- --host 127.0.0.1 --port 9000 --env production
```

| Flag | Default | Description |
|------|---------|-------------|
| `-h, --host` | `0.0.0.0` | Server bind address |
| `-p, --port` | `8080` | Server port |
| `-e, --env` | `development` | Environment (development, production, test) |
| `--config-dir` | `./config` | Config file directory |
| `--migrations-dir` | `./migrations` | Migrations directory |

### Health Check

Verify the API is running:

```bash
curl http://localhost:8080/api/v1/health
```

Expected response:

```json
{"status":"ok","version":"0.1.0"}
```

## Starting the Frontend

### Web Frontend (Development Server)

```bash
just dev-app-web
```

This starts the Dioxus web dev server. The frontend will be available at `http://localhost:8081` (or the port shown in the terminal).

### Desktop Frontend

```bash
just dev-app
```

This starts the Dioxus desktop app with a native window.

### Running Both

```bash
just dev
```

This starts both the API server and the desktop frontend.

## Environment Variables

### Backend

The API server reads configuration from:
1. `config/default.toml`
2. `config/{env}.toml` (e.g., `config/development.toml`)
3. Environment variables with `MARVEL_` prefix

Key environment variables for development:

```bash
# Server
MARVEL_SERVER__HOST=0.0.0.0
MARVEL_SERVER__PORT=8080
MARVEL_SERVER__WORKERS=8  # development override

# Database
MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel
MARVEL_DATABASE__POOL_SIZE=20  # development override

# Cache
MARVEL_CACHE__TYPE=moka
MARVEL_CACHE__TTL_SECONDS=300

# Auth
MARVEL_AUTH__PQC_ALGORITHM=ml-dsa
MARVEL_AUTH__PQC_USE_KEM=false
MARVEL_AUTH__JWT_EXPIRY_SECONDS=3600

# Logging
MARVEL_LOGGING__LEVEL=debug  # development override
MARVEL_LOGGING__FORMAT=pretty  # development override
```

### Frontend

The frontend reads:
- `MARVEL_API_URL` — the API base URL (default: `http://localhost:8080`)

```bash
MARVEL_API_URL=http://localhost:8080 cargo run -p marvel-app
```

## Default Ports

| Service | Port |
|---------|------|
| API Server | 8080 |
| Frontend (web dev server) | 8081 |
| PostgreSQL (Docker) | 5432 |
| Redis (if used) | 6379 |

## Development Workflow

1. Start PostgreSQL: `just docker-up`
2. Run migrations: `just migrate`
3. Start the API server: `just dev-api`
4. In a separate terminal, start the frontend: `just dev-app-web`
5. Open `http://localhost:8081` in your browser

## Testing the API

```bash
# Health check
curl http://localhost:8080/api/v1/health

# Register a user
curl -X POST http://localhost:8080/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123","role":null}'

# Login
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'

# List characters (requires auth)
curl http://localhost:8080/api/v1/characters \
  -H "Authorization: Bearer <access_token>"
```

See the [API Reference](api.md) for full endpoint details.

## CLI Tool

A Rust CLI tool is available for syncing characters from SuperheroAPI via the API:

```bash
# Login
just cli -- login --email user@example.com --password Password123

# Sync a single character by SuperheroAPI ID
just cli -- sync --id 1

# Search and sync characters
just cli -- search --query "spider"

# List synced characters
just cli -- list --search "spider"

# Logout
just cli -- logout
```

See the [CLI Guide](../user/cli.md) for full documentation.
