# API Contract

This document describes the API design decisions, error handling, pagination, authentication flow, and overall contract.

## API Versioning

- **Version**: v1
- **Base Path**: `/api/v1`
- **Full Base URL**: `http://{host}:{port}/api/v1`

All endpoints are prefixed with `/api/v1`. There is no version negotiation via headers or content types — the version is part of the URL path.

## Architecture

### Middleware Stack

Requests flow through the following middleware layers (in order):

```
1. rate_limit_middleware — Global, per-IP: 60 requests/minute + 10 burst (HTTP 429 when exceeded)
2. Router                — routes/api.rs, mounted under /api/v1
3. auth_middleware       — Protected group only: PQC bearer token validation and revocation check (HTTP 401)
4. Handler               — Receives AppState via Inject<AppState>; errors mapped in handlers/error.rs
```

Request logging and tracing setup come from `middleware::init_tracing` and the framework's own request logging.

### Router Structure

```
api/v1/
├── auth/
│   ├── POST /register         — Register new user
│   ├── POST /login            — Login
│   ├── POST /refresh          — Refresh access token
│   └── POST /logout           — Logout (requires auth)
├── health                     — GET /health (no auth)
├── characters/
│   ├── GET /                  — List characters (with filters)
│   ├── POST /                 — Create character (NOT routed; characters come from sync)
│   ├── GET /{id}              — Get character by ID
│   ├── PUT /{id}              — Update character
│   ├── DELETE /{id}           — Delete character
│   └── GET /{id}/powers       — Get character's powers
├── teams/
│   ├── GET /                  — List teams
│   ├── POST /                 — Create team
│   ├── GET /{id}              — Get team by ID
│   ├── PUT /{id}              — Update team
│   └── DELETE /{id}           — Delete team
├── powers/
│   ├── GET /                  — List powers (with category filter)
│   ├── POST /                 — Create power
│   ├── GET /{id}              — Get power by ID
│   ├── PUT /{id}              — Update power
│   └── DELETE /{id}           — Delete power
├── appearances/
│   ├── GET /{id}              — Get appearance by ID
│   ├── PUT /{id}              — Update appearance
│   └── DELETE /{id}           — Delete appearance
├── characters/{character_id}/appearances/
│   ├── GET /                  — List appearances for character
│   └── POST /                 — Create appearance for character
├── favorites/
│   ├── GET /                  — List user's favorites
│   ├── POST /{character_id}   — Add to favorites
│   └── DELETE /{character_id} — Remove from favorites
├── sync/
│   ├── GET /id/{id}           — Sync a character from SuperheroAPI by API ID
│   └── GET /search?q={query}  — Search and sync characters from SuperheroAPI
└── rosters/
    ├── GET /                  — List user's rosters
    ├── POST /                 — Create roster
    ├── GET /{id}              — Get roster by ID
    ├── PUT /{id}              — Update roster
    ├── DELETE /{id}           — Delete roster
    ├── POST /{id}/characters   — Add character to roster
    └── DELETE /{id}/characters/{character_id} — Remove character from roster
```

## Authentication

### Flow

1. **Register**: `POST /auth/register` with email, password, optional role
2. **Login**: `POST /auth/login` with email, password → receive access_token + refresh_token
3. **Use API**: Include `Authorization: Bearer <access_token>` header
4. **Token expires**: `POST /auth/refresh` with refresh_token → new access_token
5. **Logout**: `POST /auth/logout` with bearer token

### Token Details

| Property | Value |
|----------|-------|
| Algorithm | ML-DSA-44 (default) or SLH-DSA-SHAKE-128f |
| Access token expiry | 3600s (1 hour) |
| Refresh token expiry | 604800s (7 days) |
| Key management | PEM keys via env vars, or auto-generated at startup |

### Token Claims

| Claim | Description |
|-------|-------------|
| `sub` | User ID (UUID) |
| `email` | User email |
| `role` | User role (admin, moderator, user) |
| `exp` | Expiration timestamp |
| `iat` | Issued-at timestamp |
| `typ` | Token type: "access" or "refresh" |

### Protected Endpoints

All endpoints except the following require authentication:
- `GET /health`
- `POST /auth/register`
- `POST /auth/login`
- `POST /auth/refresh`

### CLI Client

In addition to the web and desktop frontends, the `marvel-cli` tool provides a command-line interface for interacting with the API. It handles authentication (login/logout) and token storage automatically, and provides commands for syncing characters from SuperheroAPI.

```bash
# Login (stores token in ~/.config/marvel-cli/auth.json)
marvel-cli login --email user@example.com --password Password123

# Sync a single character
marvel-cli sync --id 1

# Search and sync multiple characters
marvel-cli search --query "spider"

# List local characters
marvel-cli list --search "spider"

# Logout
marvel-cli logout
```

See the [CLI Guide](../user/cli.md) for full documentation.

### User Context

The auth middleware extracts the authenticated user and stores it in the request depot:
- `user_id` — User UUID as string
- `user_email` — User email
- `user_role` — User role string

Handlers that need the user ID use the `AuthUser` extractor.

## External API Sync

The application integrates with [SuperheroAPI](https://superheroapi.com/) to sync character data.

### Configuration

The SuperheroAPI access token is configured via the `MARVEL_EXTERNAL__SUPERHERO_API_TOKEN` environment variable or the `[external]` section in config files:

```toml
[external]
superhero_api_token = "your-token-here"
```

### Endpoints

All sync endpoints require authentication.

#### Sync Single Character

```
GET /api/v1/sync/id/{id}
```

Fetches a character from SuperheroAPI by its API ID and creates/updates it in the local database.

**Path Parameters:**
- `id` — SuperheroAPI character ID (e.g., `1` for "A-Bomb")

**Response:** `CharacterResponse` (same format as `GET /characters/{id}`)

**Example:**
```bash
curl -X GET http://localhost:8080/api/v1/sync/id/1 \
  -H "Authorization: Bearer $TOKEN"
```

#### Search and Sync

```
GET /api/v1/sync/search?q={query}
```

Searches SuperheroAPI for characters matching the query, then syncs all results into the local database.

**Query Parameters:**
- `q` — Search query (character name)

**Response:** Array of `CharacterResponse` objects for all successfully synced characters.

**Example:**
```bash
curl -X GET "http://localhost:8080/api/v1/sync/search?q=spider" \
  -H "Authorization: Bearer $TOKEN"
```

### Data Mapping

| SuperheroAPI Field | Internal Model | Mapping |
|---|---|---|
| `name` | `Character.alias` | Direct |
| `biography.full-name` | `Character.real_name` | Direct |
| `biography.alignment` | `Alignment` enum | good→Hero, bad→Villain, neutral→AntiHero |
| `powerstats.*` | `Power` entities | Each stat becomes a Power (strength/speed/durability→Physical, intelligence→Mental, power→Energy, combat→Physical) |
| `biography.publisher` | `Appearance.title` | Stored as appearance title |
| `biography.first-appearance` | `Appearance.release_date` | Year parsed from string |
| `appearance.*`, `work.*`, `connections.*` | `Character.description` | Appended as formatted text |
| `image.url` | `Character.description` | Stored as URL in description |

## Releases

Marvel movie and comic releases for the [release calendar](../user/calendar.md). The calendar reads only from Postgres; outside services are used by the sync routes. All routes need a bearer token. When `MARVEL_RELEASES__ENABLED=false` every route in this section returns **404**.

### Reading

| Method | Path | Description |
|---|---|---|
| GET | `/releases` | Releases between `start` and `end` (inclusive) |
| GET | `/releases/summary` | Per-day counts for the year heat map: `{ "start", "end", "kind", "variants", "total", "days": [{ "date", "comics", "movies" }] }` |
| GET | `/releases/{id}` | One release with its characters |
| GET | `/characters/{character_id}/releases` | Every release tagged with a character |

Query parameters for `/releases` and `/releases/summary`:

| Parameter | Default | Notes |
|---|---|---|
| `start`, `end` | required | `YYYY-MM-DD`. The range is at most 366 days, else 400 `VALIDATION_ERROR` |
| `kind` | all | `comic` or `movie` |
| `variants` | `false` | Include variant covers |
| `q` | none | Title or series contains (case-insensitive) |
| `character_id` | none | Only releases tagged with this character |

`GET /releases` returns `{ "start", "end", "kind", "variants", "count", "truncated", "releases": [Release] }`, ordered by date then title. Responses are cached for 5 minutes and the cache is cleared after every sync.

A release:

```json
{
  "id": "…", "kind": "movie", "title": "Avengers: Doomsday",
  "release_date": "2026-12-18", "status": "announced", "date_may_change": true,
  "source": "seed", "external_id": "tt21357150", "image_url": "https://…",
  "series": null, "issue_number": null, "is_variant": false, "creators": [],
  "price_cents": null, "foc_date": null,
  "imdb_id": "tt21357150", "imdb_url": "https://www.imdb.com/title/tt21357150/",
  "runtime_minutes": null, "rated": null, "director": "Anthony Russo, Joe Russo",
  "genres": [], "imdb_rating": null,
  "sync_state": "ok", "enriched_at": "2026-12-15T10:02:11Z",
  "characters": [{ "id": "…", "alias": "Iron Man", "image_url": "…" }],
  "previous_date": null
}
```

`previous_date` is set when a sync moved the release date (from `release_date_history`). `sync_state` is one of `ok`, `pending`, `needs_review`, `stale`.

### Sync (admin)

| Method | Path | Description |
|---|---|---|
| POST | `/sync/releases/movies?imdb_id=&force=` | Load `movies.toml`, upsert films, enrich from OMDb |
| POST | `/sync/releases/comics?start=&end=` | Import comics from the comic source for a window (default 8 weeks back to 26 ahead, at most 400 days) |
| GET | `/sync/releases/discover?year=` | OMDb search for Marvel films of a year not yet in `movies.toml` |
| GET | `/sync/releases/status` | Last runs, last success per kind, OMDb calls today and the daily budget (any signed-in user) |

Non-admins get 403. Each sync returns a report:

```json
{ "kind": "movies", "outcome": "partial", "total": 40, "created": 0, "updated": 40,
  "enriched": 12, "needs_review": 0, "pending": 28, "failed": 0, "tagged": 0,
  "omdb_calls": 12, "messages": ["OMDb daily budget of 900 calls reached; …"] }
```

`outcome` is `success`, `partial`, `failed`, `skipped` (nothing to do, e.g. no OMDb key) or `already_running` (another sync of the same kind holds the lock). The CLI maps them to exit codes 0, 2, 1, 0 and 0.

`POST /sync/{id}`, `/sync/search` and `/sync/all` also tag the synced characters with their releases and add a `releases` summary to each character (`{ "movies", "comics", "omdb_calls" }`). Pass `skip_releases=true` to leave releases out.

## Error Handling

### Error Response Format

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "character not found",
    "details": [
      {
        "field": "id",
        "message": "must be a valid UUID"
      }
    ]
  }
}
```

### Error Codes and HTTP Status Mapping

| Error Code | HTTP Status | When |
|------------|-------------|------|
| `BAD_REQUEST` | 400 | Malformed request body, invalid parameters |
| `VALIDATION_ERROR` | 400 | Validation failed (field-level errors in `details`) |
| `UNAUTHORIZED` | 401 | Missing, malformed, or invalid/expired token |
| `FORBIDDEN` | 403 | Authenticated but insufficient permissions |
| `NOT_FOUND` | 404 | Resource not found |
| `CONFLICT` | 409 | Resource conflict (e.g., duplicate email) |
| `RATE_LIMITED` | 429 | Rate limit exceeded |
| `INTERNAL_ERROR` | 500 | Unexpected server error |

### Error Categories

Errors are categorized via `ErrorCategory`:
- `NotFound` → 404
- `ValidationError` → 400
- `Unauthorized` → 401
- `Forbidden` → 403
- `Conflict` → 409
- `RateLimited` → 429
- `Internal` → 500 (covers Database, Cache, Auth, Serialization, External errors)

## Pagination

### Request Parameters

| Parameter | Type | Default | Max | Description |
|-----------|------|---------|-----|-------------|
| `page` | integer | 1 | — | Page number (1-indexed) |
| `limit` | integer | 20 | 100 | Items per page |

### Response Format

```json
{
  "data": [...],
  "page": 1,
  "limit": 20,
  "total": 150
}
```

### Constants

- `MAX_PAGE_SIZE`: 100
- `DEFAULT_PAGE_SIZE`: 20

## Rate Limiting

### Behavior

- Applied globally to every route, including `/health` and `/auth/*`
- Limits are tracked per client IP as reported by the framework (`request.ip()`); behind a proxy all clients may share one IP
- Allowed requests per window = 60 + 10 burst = 70
- Fixed 60-second window per IP, reset on the first request after it expires
- Exceeded requests return HTTP 429; no `X-RateLimit-*` headers are sent
- State is in memory, per API instance

The values are fixed in `crates/marvel-api/src/middleware/rate_limit.rs`. The `[rate_limit]` config section (`requests_per_minute`, `burst`, and the production override of 120) is loaded but not applied yet.

## Filtering

### Characters

| Parameter | Type | Values |
|-----------|------|--------|
| `team_id` | UUID | Team ID |
| `power_id` | UUID | Power ID |
| `alignment` | string | `hero`, `villain`, `anti_hero` |
| `media_type` | string | `comic`, `film`, `tv`, `game` |
| `search` | string | Partial match on alias or real name |

### Powers

| Parameter | Type | Values |
|-----------|------|--------|
| `category` | string | `physical`, `energy`, `mental`, `cosmic`, `tech` |

### Teams

| Parameter | Type | Description |
|-----------|------|-------------|
| `search` | string | Partial match on team name |

## Request/Response Conventions

### Request Bodies

- All request bodies are JSON
- Content-Type: `application/json`
- Field names use snake_case

### Response Bodies

- All response bodies are JSON
- Content-Type: `application/json`
- Field names use snake_case
- Timestamps are ISO 8601 format (e.g., `2024-01-01T00:00:00Z`)

### Success Responses

| HTTP Status | Description |
|-------------|-------------|
| 200 OK | Successful GET, PUT, DELETE |
| 201 Created | Successful POST |

### IDs

All entity IDs are UUID v4 strings:

```
550e8400-e29b-41d4-a716-446655440000
```

## CORS

This repository registers **no CORS middleware** of its own. Cross-origin behaviour is whatever the Laravel-Rust framework does by default. The web dev server (`http://localhost:3000`) and the Docker frontend (`http://localhost:8081`) are both different origins from the API (`http://localhost:8080`), so check the headers before relying on them:

```bash
curl -D - -o /dev/null -H "Origin: http://localhost:3000" http://localhost:8080/api/v1/health
```

The desktop app is not subject to browser CORS rules.

If explicit CORS handling is needed, add a middleware in `crates/marvel-api/src/bootstrap.rs` (`with_middleware`) that allows `GET, POST, PUT, DELETE, OPTIONS` and the `Content-Type` and `Authorization` headers. Credentials are not needed: the API uses Bearer tokens, not cookies. In production, list specific origins rather than `*`.
