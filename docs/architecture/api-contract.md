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
1. LoggingMiddleware     — Logs request/response info
2. StateHandler          — Injects AppState into request depot
3. RateLimitMiddleware   — Per-IP rate limiting
4. AuthMiddleware        — PQC bearer token validation (on protected routes)
5. Router → Handler      — Route to the appropriate handler
```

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
│   ├── POST /                 — Create character (not in current routes)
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

### Configuration

| Setting | Default (dev) | Default (prod) |
|---------|---------------|----------------|
| `requests_per_minute` | 60 | 120 |
| `burst` | 10 | 10 |

### Behavior

- Limits are tracked per IP address using `X-Forwarded-For` header
- Total allowed requests = `requests_per_minute + burst`
- Uses a rolling 60-second window
- Exceeded requests return HTTP 429

### Response Headers

```
X-RateLimit-Limit: 70
```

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

The API server includes CORS middleware for cross-origin requests (e.g., frontend on port 8081 accessing API on port 8080, or desktop app making HTTP requests).

### Configuration

| Setting | Value |
|---------|-------|
| Allowed origins | All (`*`) |
| Allowed methods | GET, POST, PUT, DELETE, OPTIONS |
| Allowed headers | `Content-Type`, `Authorization` |
| Credentials | Not enabled (uses Bearer PQC token, not cookies) |

### Preflight Requests

OPTIONS requests are automatically handled by the CORS middleware and return appropriate `Access-Control-Allow-*` headers.

### Production Note

For production, restrict allowed origins to specific domains instead of `*`:

```rust
let cors = Cors::new()
    .allow_origin(["https://your-frontend-domain.com"])
    .allow_methods(...)
    .allow_headers(vec!["Content-Type", "Authorization"]);
```

> **Note**: `allow_credentials(true)` cannot be combined with `allow_origin(Any)` in Salvo's CORS implementation.

### Production Note

For production, restrict allowed origins to specific domains instead of `*`:

```rust
let cors = Cors::new()
    .allow_origin(["https://your-frontend-domain.com"])
    .allow_methods(...)
    .allow_headers(vec!["Content-Type", "Authorization"]);
```
