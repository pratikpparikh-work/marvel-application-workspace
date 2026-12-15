# REST API Reference

Complete reference for the Marvel Character Manager REST API.

## Base URL

```
http://{host}:{port}/api/v1
```

Default: `http://localhost:8080/api/v1`

## Authentication

All endpoints except `/auth/register`, `/auth/login`, `/auth/refresh`, and `/health` require a Bearer PQC token in the `Authorization` header:

```
Authorization: Bearer <access_token>
```

Access tokens expire after 1 hour (3,600 seconds). Use the `/auth/refresh` endpoint with a refresh token to get a new access token.

## Error Response Format

All errors return a structured JSON response:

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

### Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `BAD_REQUEST` | 400 | Malformed request, invalid parameters |
| `VALIDATION_ERROR` | 400 | Validation failed (field-level errors in `details`) |
| `UNAUTHORIZED` | 401 | Missing or invalid authentication token |
| `FORBIDDEN` | 403 | Authenticated but insufficient permissions |
| `NOT_FOUND` | 404 | Resource not found |
| `CONFLICT` | 409 | Resource conflict (e.g., duplicate email) |
| `RATE_LIMITED` | 429 | Rate limit exceeded |
| `INTERNAL_ERROR` | 500 | Unexpected server error |

## Pagination

All list endpoints support pagination via query parameters:

| Parameter | Type | Default | Max | Description |
|-----------|------|---------|-----|-------------|
| `page` | integer | 1 | — | Page number (1-indexed) |
| `limit` | integer | 20 | 100 | Items per page |

Response format includes pagination metadata:

```json
{
  "data": [...],
  "page": 1,
  "limit": 20,
  "total": 150
}
```

## Rate Limiting

- 60 requests per minute + 10 burst per client IP, in all environments (the `[rate_limit]` config is not applied yet)
- Exceeded: HTTP 429; no rate-limit headers are sent

---

## Health Check

### `GET /health`

Returns server health status. No authentication required.

**Response** `200 OK`

```json
{
  "status": "ok",
  "version": "0.1.0"
}
```

---

## Authentication

### `POST /auth/register`

Register a new user account.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `email` | string | Yes | Valid email address |
| `password` | string | Yes | 8-128 characters, must include uppercase, lowercase, and digit |

New accounts always get the `user` role. A `role` field in the body is ignored, so clients can't register themselves as `admin`.

```json
{
  "email": "user@example.com",
  "password": "Password123"
}
```

**Response** `201 Created`

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "role": "user",
  "created_at": "2024-01-01T00:00:00Z"
}
```

---

### `POST /auth/login`

Authenticate and receive access/refresh tokens.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `email` | string | Yes | User email |
| `password` | string | Yes | User password |

```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response** `200 OK`

```json
{
  "access_token": "header.payload.signature",
  "refresh_token": "header.payload.signature",
  "expires_in": 3600,
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "role": "admin"
  }
}
```

---

### `POST /auth/refresh`

Refresh an expired access token using a refresh token.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `refresh_token` | string | Yes | Valid refresh token |

```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Response** `200 OK`

```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_in": 3600
}
```

---

### `POST /auth/logout`

Revoke the current access token and, optionally, a refresh token. Revoked tokens are stored as SHA-256 hashes in the `revoked_tokens` table and are rejected until they expire.

**Headers**

```
Authorization: Bearer <access_token>
```

**Request body** (optional)

```json
{
  "refresh_token": "<refresh_token>"
}
```

**Response** `200 OK`

```json
{
  "success": true
}
```

---

## Characters

> There is no `POST /characters` route. Characters are created by the [sync endpoints](#sync-external-api) (or seed data).

### `GET /characters`

List characters with optional filtering and search.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |
| `team_id` | UUID | No | Filter by team affiliation |
| `power_id` | UUID | No | Filter by power |
| `alignment` | string | No | `hero`, `villain`, or `anti_hero` |
| `media_type` | string | No | `comic`, `film`, `tv`, or `game` |
| `search` | string | No | Search by alias or real name |

**Response** `200 OK`

```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "alias": "Spider-Man",
      "real_name": "Peter Parker",
      "description": "Your friendly neighborhood Spider-Man",
      "alignment": "hero",
      "status": "active",
      "affiliation": {
        "id": "550e8400-e29b-41d4-a716-446655440001",
        "name": "Avengers"
      },
      "powers": [
        {
          "id": "550e8400-e29b-41d4-a716-446655440010",
          "name": "Super Strength",
          "category": "physical"
        }
      ],
      "appearances_count": 3,
      "image_url": "https://www.superherotoo.com/images/620.jpg",
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "page": 1,
  "limit": 20,
  "total": 12
}
```

---

### `GET /characters/{id}`

Get a single character by ID.

**Response** `200 OK` — Same format as a single character object in the list response.

**Error** `404 Not Found` — If the character does not exist.

---

### `PUT /characters/{id}`

Update a character.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `alias` | string | Yes | Character alias (max 100 chars) |
| `real_name` | string | Yes | Real name (max 100 chars) |
| `description` | string | No | Character description |
| `alignment` | string | Yes | `hero`, `villain`, or `anti_hero` |
| `status` | string | Yes | `active`, `retired`, or `deceased` |
| `affiliation_id` | UUID | No | Team ID |
| `power_ids` | array of UUIDs | Yes | Associated power IDs |

```json
{
  "alias": "Spider-Man",
  "real_name": "Peter Parker",
  "description": "Updated description",
  "alignment": "hero",
  "status": "active",
  "affiliation_id": "550e8400-e29b-41d4-a716-446655440001",
  "power_ids": ["550e8400-e29b-41d4-a716-446655440010"]
}
```

**Response** `200 OK` — Updated character object.

---

### `DELETE /characters/{id}`

Delete a character.

**Response** `200 OK`

```json
{
  "deleted": true
}
```

---

### `GET /characters/{id}/powers`

Get the powers associated with a character.

**Response** `200 OK`

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "alias": "Spider-Man",
  "powers": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440010",
      "name": "Super Strength",
      "category": "physical"
    }
  ]
}
```

---

## Teams

### `GET /teams`

List teams.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |
| `search` | string | No | Search by team name |

**Response** `200 OK`

```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440001",
      "name": "Avengers",
      "description": "Earth's mightiest heroes",
      "characters_count": 4,
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "page": 1,
  "limit": 20,
  "total": 3
}
```

---

### `POST /teams`

Create a new team.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Team name (max 100 chars) |
| `description` | string | No | Team description |

**Response** `201 Created`

---

### `GET /teams/{id}`

Get a single team by ID.

**Response** `200 OK` — Same format as a team object in the list response.

---

### `PUT /teams/{id}`

Update a team.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Team name |
| `description` | string | No | Team description |

**Response** `200 OK` — Updated team object.

---

### `DELETE /teams/{id}`

Delete a team.

**Response** `200 OK`

```json
{ "deleted": true }
```

---

## Powers

### `GET /powers`

List powers with optional category filter.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |
| `category` | string | No | `physical`, `energy`, `mental`, `cosmic`, or `tech` |

**Response** `200 OK`

```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440010",
      "name": "Super Strength",
      "description": "Enhanced physical strength",
      "category": "physical",
      "characters_count": 5,
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "page": 1,
  "limit": 20,
  "total": 8
}
```

---

### `POST /powers`

Create a new power.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Power name (max 100 chars) |
| `description` | string | No | Power description |
| `category` | string | Yes | `physical`, `energy`, `mental`, `cosmic`, or `tech` |

**Response** `201 Created`

---

### `GET /powers/{id}`

Get a single power by ID.

**Response** `200 OK`

---

### `PUT /powers/{id}`

Update a power.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Power name |
| `description` | string | No | Power description |
| `category` | string | Yes | Power category |

**Response** `200 OK`

---

### `DELETE /powers/{id}`

Delete a power.

**Response** `200 OK`

```json
{ "deleted": true }
```

---

## Appearances

### `GET /characters/{character_id}/appearances`

List appearances for a character.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |

**Response** `200 OK`

```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440020",
      "character_id": "550e8400-e29b-41d4-a716-446655440000",
      "title": "Spider-Man: Homecoming",
      "media_type": "film",
      "release_date": "2017-07-07",
      "created_at": "2024-01-01T00:00:00Z"
    }
  ],
  "page": 1,
  "limit": 20,
  "total": 3
}
```

---

### `POST /characters/{character_id}/appearances`

Create an appearance for a character.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `title` | string | Yes | Appearance title |
| `media_type` | string | Yes | `comic`, `film`, `tv`, or `game` |
| `release_date` | string | No | Release date (ISO 8601: YYYY-MM-DD) |

**Response** `201 Created`

---

### `GET /appearances/{id}`

Get a single appearance by ID.

**Response** `200 OK`

---

### `PUT /appearances/{id}`

Update an appearance.

**Request Body** — Same as create.

**Response** `200 OK`

---

### `DELETE /appearances/{id}`

Delete an appearance.

**Response** `200 OK`

```json
{ "deleted": true }
```

---

## Favorites

### `GET /favorites`

List the authenticated user's favorite characters.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |

**Response** `200 OK` — Paginated list of `CharacterSummary` objects.

---

### `POST /favorites/{character_id}`

Add a character to the authenticated user's favorites.

**Response** `200 OK`

```json
{ "favorite": true }
```

---

### `DELETE /favorites/{character_id}`

Remove a character from the authenticated user's favorites.

**Response** `200 OK`

```json
{ "favorite": false }
```

---

## Rosters

### `GET /rosters`

List the authenticated user's custom rosters.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `page` | integer | No | Page number (default: 1) |
| `limit` | integer | No | Items per page (default: 20, max: 100) |

**Response** `200 OK`

```json
{
  "data": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440030",
      "user_id": "550e8400-e29b-41d4-a716-446655440000",
      "name": "My Hero Team",
      "characters": [
        {
          "id": "550e8400-e29b-41d4-a716-446655440000",
          "alias": "Spider-Man",
          "real_name": "Peter Parker",
          "alignment": "hero",
          "status": "active"
        }
      ],
      "created_at": "2024-01-01T00:00:00Z",
      "updated_at": "2024-01-01T00:00:00Z"
    }
  ],
  "page": 1,
  "limit": 20,
  "total": 1
}
```

---

### `POST /rosters`

Create a new roster.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Roster name (max 100 chars) |

**Response** `201 Created`

---

### `GET /rosters/{id}`

Get a single roster by ID.

**Response** `200 OK` — Same format as a roster object in the list response.

---

### `PUT /rosters/{id}`

Update a roster.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `name` | string | Yes | Roster name |

**Response** `200 OK`

---

### `DELETE /rosters/{id}`

Delete a roster.

**Response** `200 OK`

```json
{ "deleted": true }
```

---

### `POST /rosters/{id}/characters`

Add a character to a roster.

**Request Body**

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `character_id` | UUID | Yes | Character to add |

**Response** `200 OK`

```json
{ "added": true }
```

---

### `DELETE /rosters/{id}/characters/{character_id}`

Remove a character from a roster.

**Response** `200 OK`

```json
{ "removed": true }
```

---

## Sync (External API)

### `GET /sync/id/{id}`

Sync a character from SuperheroAPI by its API ID.

Sync is idempotent. Characters are matched on `external_id` (the SuperheroAPI ID): an existing character gets its alignment and `image_url` refreshed, and a new one is created with both set. Requires `SUPERHERO_API_TOKEN` (or `MARVEL_EXTERNAL__SUPERHERO_API_TOKEN`).

**Path Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `id` | string | Yes | SuperheroAPI character ID (e.g., `1`) |

**Response** `200 OK` — `CharacterResponse` (same format as `GET /characters/{id}`)

---

### `GET /sync/search?q={query}`

Search SuperheroAPI for characters and sync all results.

**Query Parameters**

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q` | string | Yes | Search query (character name) |

**Response** `200 OK` — Array of `CharacterResponse` objects

---

## Data Types

### Alignment

| Value | Description |
|-------|-------------|
| `hero` | Heroic character |
| `villain` | Villainous character |
| `anti_hero` | Anti-hero character |

### Status

| Value | Description |
|-------|-------------|
| `active` | Active character |
| `retired` | Retired character |
| `deceased` | Deceased character |

### Power Category

| Value | Description |
|-------|-------------|
| `physical` | Physical abilities |
| `energy` | Energy manipulation |
| `mental` | Mental abilities |
| `cosmic` | Cosmic-level powers |
| `tech` | Technology-based |

### Media Type

| Value | Description |
|-------|-------------|
| `comic` | Comic book |
| `film` | Movie/film |
| `tv` | Television series |
| `game` | Video game |

### Role

| Value | Description |
|-------|-------------|
| `admin` | Full access (default) |
| `moderator` | Elevated access |
| `user` | Standard user |

### Id (UUID)

All entity IDs are UUIDs (v4), serialized as strings:

```
550e8400-e29b-41d4-a716-446655440000
```
