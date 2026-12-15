# CLI Guide

The `marvel-cli` is a command-line tool for syncing characters from SuperheroAPI into the Marvel Character Manager via the REST API. It uses `clap` for argument parsing and `reqwest` for HTTP communication.

## Prerequisites

- The Marvel API server must be running (`just dev-api`)
- A registered user account (use `marvel-cli login` or the web UI)
- A valid SuperheroAPI access token configured on the server (`MARVEL_EXTERNAL__SUPERHERO_API_TOKEN`)

## Installation

```bash
# Build the CLI
just cli-build

# Or run directly without building
just cli -- --help
```

The compiled binary will be at `target/debug/marvel-cli`.

## Commands

### `login`

Authenticate with the API server and store your access token locally.

```bash
marvel-cli login \
  --email user@example.com \
  --password Password123 \
  --api-url http://localhost:8080
```

**Options:**
- `--email` / `-e` — Your registered email address (required)
- `--password` / `-p` — Your password (required)
- `--api-url` — Base URL of the API server (default: `http://localhost:8080`)

Tokens are stored encrypted on disk at `~/.config/marvel-cli/auth.json` (platform-dependent).

### `logout`

Clear stored authentication tokens.

```bash
marvel-cli logout
```

### `whoami`

Display the currently authenticated user and a quick database summary.

```bash
marvel-cli whoami
```

### `sync`

Sync a single character from SuperheroAPI by its API ID into the local PostgreSQL database.

```bash
marvel-cli sync --id 1
```

This calls `GET /api/v1/sync/id/{id}` and stores the character (with powers and appearances) in the database. The character ID `1` corresponds to "A-Bomb" in SuperheroAPI.

**Options:**
- `--id` / `-i` — SuperheroAPI character ID (required)

### `search`

Search SuperheroAPI for characters matching a query and sync all results into the local database.

```bash
marvel-cli search --query "spider"
```

This calls `GET /api/v1/sync/search?q={query}` and syncs every matching character.

**Options:**
- `--query` / `-q` — Search query (character name) (required)

### `sync-all`

Sync all known Marvel characters from the built-in catalog into the local database. This is useful for bulk offline syncing.

```bash
marvel-cli sync-all
```

This reads the built-in catalog (`assets/marvel_characters.json`) which contains ~60 well-known Marvel characters, and syncs each one via the API.

**Options:**
- `--limit` / `-l` — Maximum number of characters to sync (default: 0 = all)
- `--delay-seconds` — Seconds to wait between sync requests (default: 1, helps avoid rate limits)
- `--catalog` — Path to a custom catalog JSON file (default: `marvel_characters.json`)

**Example with custom catalog and rate limiting:**

```bash
marvel-cli sync-all --limit 10 --delay-seconds 2
```

### Catalog File Format

The catalog is a JSON array of character objects. The built-in catalog is at `crates/marvel-cli/assets/marvel_characters.json`. You can create a custom catalog:

```json
[
    {"id": "173", "name": "Spider-Man", "publisher": "Marvel"},
    {"id": "115", "name": "Iron Man", "publisher": "Marvel"},
    {"id": "192", "name": "Thor", "publisher": "Marvel"}
]
```

Only entries with `"publisher": "Marvel"` are synced. The `id` field must match the SuperheroAPI character ID.

### `releases`

Release calendar commands. Listing needs any signed-in user; the sync commands need an admin.

| Command | What it does |
|---|---|
| `releases list [--view day\|3day\|workweek\|week\|month\|year] [--date D] [--start D --end D] [--kind comic\|movie\|all] [--variants] [-q TEXT]` | Prints the releases for a calendar range, grouped by day |
| `releases sync-movies [--imdb-id ttNNN] [--force] [--delay-seconds N]` | Loads `data/releases/movies.toml` and enriches the films from OMDb |
| `releases sync-comics [--start D] [--end D]` | Imports comics from the comic source (default window 8 weeks back to 26 ahead) |
| `releases sync-all [--delay-seconds N]` | Movies, then comics |
| `releases discover --year N` | Lists OMDb Marvel films for a year that aren't in `movies.toml` yet |
| `releases status` | Last runs, last success per kind, and OMDb calls used today against the daily budget |

```bash
marvel-cli releases list --view week --date 2026-12-16
marvel-cli releases sync-movies
marvel-cli releases status
```

Sync commands print a summary (new, updated, enriched, needs review, pending, failed, OMDb calls) and exit with **0** on success, **2** on a partial run (some items pending or failed), **1** on failure. A sync that finds another sync of the same kind running prints `movies sync already running` and exits 0.

`sync`, `search` and `sync-all` also tag the characters with their films and comics and print a line such as `Releases: 9 films, 5 comics (1 OMDb call)`. Add `--skip-releases` to leave releases out.

### `list`

List characters from the local database (verifies the sync worked).

```bash
marvel-cli list --page 1 --limit 20 --search "spider"
```

**Options:**
- `--page` / `-p` — Page number (default: 1)
- `--limit` / `-l` — Items per page (default: 20, max: 100)
- `--search` — Filter by alias or real name

## Global Options

These can be specified on any subcommand:

| Option | Default | Description |
|--------|---------|-------------|
| `--api-url` | `http://localhost:8080` | Base URL of the Marvel API server |
| `--log-level` | `info` | Log level: `error`, `warn`, `info`, `debug`, `trace` |

## Authentication Flow

1. Run `marvel-cli login` with your credentials
2. The CLI sends a `POST /api/v1/auth/login` request
3. The API returns an access token and refresh token
4. The CLI stores these tokens locally
5. Subsequent commands automatically attach the `Authorization: Bearer <token>` header

If you receive a `401 Unauthorized` error, run `marvel-cli login` again to refresh your session.

## Examples

```bash
# Full workflow: login, sync, verify

# 1. Login
marvel-cli login --email admin@marvel-app.example.com --password Password123

# 2. Sync a single character
marvel-cli sync --id 1

# 3. Search and sync multiple characters
marvel-cli search --query "spider"

# 4. Sync all characters from the built-in catalog
marvel-cli sync-all --limit 20 --delay-seconds 2

# 5. List synced characters
marvel-cli list --search "spider"

# 6. Logout when done
marvel-cli logout
```

## Troubleshooting

### "Not authenticated" error

Run `marvel-cli login` first to store your access token.

### "Connection refused" error

Ensure the API server is running:

```bash
just dev-api
```

### "Invalid email or password"

- Verify your credentials are correct
- If you haven't registered yet, register via the web UI or API:
  ```bash
  curl -X POST http://localhost:8080/api/v1/auth/register \
    -H "Content-Type: application/json" \
    -d '{"email":"user@example.com","password":"Password123","role":null}'
  ```

### Sync returns empty results

- Ensure `SUPERHERO_API_TOKEN` is set in your `.env` file or environment
- Verify the token is valid at [SuperheroAPI](https://superheroapi.com/)
- Check the API server logs for external service errors

## Architecture

The CLI is a thin client that calls the Marvel API server. All data storage happens in PostgreSQL via the API server — the CLI itself does not connect to the database directly. This maintains the clean architecture separation where the CLI is a presentation-layer client.

```
marvel-cli (clap + reqwest)
    │
    │ HTTP (REST API)
    ▼
marvel-api (Laravel-Rust server)
    │
    │ SQL (Laravel-Rust DB layer)
    ▼
PostgreSQL
```
