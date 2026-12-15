# Running the Application Locally

This guide covers how to start the API server and frontend for local development.

## Starting the API Server

```bash
just dev-api
```

This starts the Laravel-Rust API server with the following defaults:
- Host: `0.0.0.0`
- Port: `8080`
- Environment: `development`
- Config directory: `./config`

It does **not** run migrations. Run `just migrate` first (migrations are compiled into the binary).

### With Auto-Reload

```bash
just dev-api-watch
```

This uses `cargo-watch` to automatically restart the server when source files change.

### Changing Host, Port and Environment

`marvel-api` takes no server flags of its own. Use environment variables:

```bash
MARVEL_SERVER__HOST=127.0.0.1 MARVEL_SERVER__PORT=9000 MARVEL_ENV=production cargo run -p marvel-api
```

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_SERVER__HOST` | `0.0.0.0` | Server bind address |
| `MARVEL_SERVER__PORT` | `8080` | Server port |
| `MARVEL_ENV` | `development` | Selects `config/{env}.toml` (development, production, test) |
| `MARVEL_CONFIG_DIR` | `./config` | Config file directory |

### Framework Commands

The binary also exposes Laravel-Rust console commands as subcommands:

| Command | just recipe | Purpose |
|---------|-------------|---------|
| `marvel-api migrate` | `just migrate` | Run pending migrations |
| `marvel-api migrate:status` | `just migrate-status` | List migrations and whether they ran |
| `marvel-api migrate:fresh` | `just migrate-reset` | Drop all tables and re-run every migration |
| `marvel-api make:migration <name>` | `just migrate-create` | Create a migration file |
| `marvel-api route:list` | `just route-list` | List registered routes |
| `marvel-api list` | - | List every available command |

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

This runs `dx serve --platform web -p marvel-app --port 3000`. The frontend is available at `http://localhost:3000`. It needs `dx` 0.8.0-alpha.4 (see [Setup](setup.md)).

### Desktop Frontend

```bash
just dev-app
```

This runs `dx serve --platform desktop -p marvel-app` and opens a native window. Always start the desktop app through `dx`: plain `cargo run` doesn't bundle the CSS, so the window opens unstyled.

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

The frontend reads `MARVEL_API_URL`, the API base URL (default `http://localhost:8080`). It is read with `option_env!`, so it is fixed **when the app is compiled**, not when it runs:

```bash
MARVEL_API_URL=http://localhost:9000 dx serve --platform web -p marvel-app --port 3000
```

## Default Ports

| Service | Port |
|---------|------|
| API Server | 8080 |
| Frontend (web dev server, `just dev-app-web`) | 3000 |
| Frontend (Docker nginx, `just docker-up`) | 8081 |
| PostgreSQL (Docker) | 5432 |

## Development Workflow

1. Start PostgreSQL only: `just db-up`
2. Run migrations: `just migrate`
3. Start the API server: `just dev-api`
4. In a separate terminal, start the frontend: `just dev-app-web` (or `just dev-app` for desktop)
5. Open `http://localhost:3000` in your browser

To run everything in containers instead, use `just docker-up` and open `http://localhost:8081`. The API container applies pending migrations when it starts.

## Testing the API

```bash
# Health check
curl http://localhost:8080/api/v1/health

# Register a user
curl -X POST http://localhost:8080/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password123"}'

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
