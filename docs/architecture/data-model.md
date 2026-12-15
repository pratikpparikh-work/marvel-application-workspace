# Data Model

This document describes the database schema, entity relationships, and constraints.

## Database

- **Type**: PostgreSQL 16
- **Access**: Laravel-Rust database layer
- **Migrations**: forward-only Rust files in `migrations/`, embedded in `marvel-api` (see [Migration Guide](../operator/migrations.md))
- **Extensions**: `uuid-ossp` (UUID generation), `pg_trgm` (trigram matching)

## Entity Relationship Diagram

```
┌──────────┐       ┌────────────┐
│  users   │       │   teams    │
└────┬─────┘       └──────┬─────┘
     │                    │
     │                    │
     │                    ▼
     │              ┌────────────┐
     │              │ characters │
     │              └────┬───────┘
     │                   │
     │                   │
     │    ┌──────────────┼──────────────┐
     │    │              │              │
     │    ▼              ▼              ▼
     │ ┌────────┐  ┌──────────┐  ┌────────────┐
     │ │powers  │  │character_│  │appearances │
     │ └────┬───┘  │  powers  │  └────────────┘
     │      │      └────┬─────┘
     │      │           │
     │      └───────────┼──────────┐
     │                  │          │
     │                  ▼          ▼
     │            ┌──────────┐ ┌────────────┐
     │            │favorites │ │roster_     │
     │            └──────────┘ │characters  │
     │                          └────┬───────┘
     │                               │
     │                               ▼
     │                      ┌──────────────┐
     │                      │custom_rosters│
     │                      └──────────────┘
     │                               │
     └───────────────────────────────┘
                                     │
                                     ▼
                            (roster belongs to user)
```

## Table Schemas

### users

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | User ID |
| `email` | TEXT | NOT NULL, UNIQUE | User email |
| `password_hash` | TEXT | NOT NULL | Argon2id hash |
| `role` | TEXT | NOT NULL, DEFAULT 'user', CHECK (role IN ('admin', 'moderator', 'user')) | User role |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last update timestamp |

**Indexes**: `idx_users_role` on `role`

### teams

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Team ID |
| `name` | TEXT | NOT NULL, UNIQUE | Team name |
| `description` | TEXT | — | Team description |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last update timestamp |

### characters

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Character ID |
| `alias` | TEXT | NOT NULL | Character alias (e.g., "Spider-Man") |
| `real_name` | TEXT | NOT NULL | Real name (e.g., "Peter Parker") |
| `description` | TEXT | — | Character biography |
| `alignment` | TEXT | NOT NULL, CHECK (alignment IN ('hero', 'villain', 'anti_hero')) | Moral alignment |
| `status` | TEXT | NOT NULL, DEFAULT 'active', CHECK (status IN ('active', 'retired', 'deceased')) | Character status |
| `affiliation_id` | UUID | REFERENCES teams(id) ON DELETE SET NULL | Team affiliation |
| `image_url` | TEXT | — | Portrait URL, set by SuperheroAPI sync (migration `000010`) |
| `external_id` | TEXT | UNIQUE when not null | SuperheroAPI ID; sync matches on it (migration `000010`) |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last update timestamp |

**Indexes**:
- `idx_characters_external_id` UNIQUE on `external_id` WHERE `external_id IS NOT NULL`
- `idx_characters_affiliation` on `affiliation_id`
- `idx_characters_alignment` on `alignment`
- `idx_characters_status` on `status`
- `idx_characters_alias_trgm` on `alias` USING gin(alias gin_trgm_ops)

### powers

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Power ID |
| `name` | TEXT | NOT NULL | Power name |
| `description` | TEXT | — | Power description |
| `category` | TEXT | NOT NULL, CHECK (category IN ('physical', 'energy', 'mental', 'cosmic', 'tech')) | Power category |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last update timestamp |

### character_powers (Junction Table)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `character_id` | UUID | NOT NULL, REFERENCES characters(id) ON DELETE CASCADE | Character ID |
| `power_id` | UUID | NOT NULL, REFERENCES powers(id) ON DELETE CASCADE | Power ID |
| **Primary Key** | — | (character_id, power_id) | Composite PK |

### appearances

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Appearance ID |
| `character_id` | UUID | NOT NULL, REFERENCES characters(id) ON DELETE CASCADE | Character ID |
| `title` | TEXT | NOT NULL | Appearance title |
| `media_type` | TEXT | NOT NULL, CHECK (media_type IN ('comic', 'film', 'tv', 'game')) | Media type |
| `release_date` | DATE | — | Release date |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |

**Indexes**:
- `idx_appearances_character` on `character_id`
- `idx_appearances_media_type` on `media_type`

### favorites

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `user_id` | UUID | NOT NULL, REFERENCES users(id) ON DELETE CASCADE | User ID |
| `character_id` | UUID | NOT NULL, REFERENCES characters(id) ON DELETE CASCADE | Character ID |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| **Primary Key** | — | (user_id, character_id) | Composite PK |

**Indexes**:
- `idx_favorites_user` on `user_id`
- `idx_favorites_character` on `character_id`

### custom_rosters

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `id` | UUID | PRIMARY KEY, DEFAULT gen_random_uuid() | Roster ID |
| `user_id` | UUID | NOT NULL, REFERENCES users(id) ON DELETE CASCADE | Owner user ID |
| `name` | TEXT | NOT NULL | Roster name |
| `created_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Creation timestamp |
| `updated_at` | TIMESTAMPTZ | NOT NULL, DEFAULT now() | Last update timestamp |

**Indexes**: `idx_rosters_user` on `user_id`

### roster_characters (Junction Table)

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `roster_id` | UUID | NOT NULL, REFERENCES custom_rosters(id) ON DELETE CASCADE | Roster ID |
| `character_id` | UUID | NOT NULL, REFERENCES characters(id) ON DELETE CASCADE | Character ID |
| **Primary Key** | — | (roster_id, character_id) | Composite PK |

### revoked_tokens

Created by migration `000011`. Written by logout, read on every authenticated request and on refresh.

| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| `token_hash` | TEXT | PRIMARY KEY | SHA-256 hex of the revoked token |
| `expires_at` | BIGINT | NOT NULL | Token expiry (Unix seconds) |
| `revoked_at` | TIMESTAMPTZ | NOT NULL, DEFAULT NOW() | When it was revoked |

**Indexes**: `idx_revoked_tokens_expires_at` on `expires_at`

### releases

One row per movie or comic release (migration 12). Seeded with 40 Marvel Studios films and 15 demo comics by migration 13.

| Column | Type | Notes |
|--------|------|-------|
| id | UUID | PK |
| kind | TEXT | `comic` or `movie` |
| title | TEXT | |
| release_date | DATE | Effective date shown in the calendar |
| release_date_override | DATE | Curated date from `movies.toml`; wins over OMDb |
| source, external_id | TEXT | `seed` + IMDb ID for films, `file` + file id for comics. `UNIQUE (source, external_id)` |
| imdb_id | TEXT | UNIQUE. One row per film however many characters share it |
| series, issue_number, is_variant, creators, price_cents, foc_date | | Comic fields |
| runtime_minutes, rated, director, genres, imdb_rating | | Movie fields from OMDb |
| image_url, description | TEXT | Poster or cover, plot or summary |
| status | TEXT | `released`, `announced`, `cancelled` (cancelled is hidden) |
| sync_state | TEXT | `ok`, `pending` (enrichment deferred), `needs_review` (title mismatch, likely duplicate), `stale` (missing from source for 30 days) |
| last_seen_at, enriched_at | TIMESTAMPTZ | When a sync last saw it and last enriched it |

Indexes: `release_date`, `(kind, release_date) WHERE NOT is_variant`.

### release_characters (Junction Table)

| Column | Type | Constraints |
|--------|------|-------------|
| release_id | UUID | FK → releases.id ON DELETE CASCADE |
| character_id | UUID | FK → characters.id ON DELETE CASCADE |

PK `(release_id, character_id)`. Written by character sync (`characters` lists in `movies.toml`), comic import (`characters` refs in the JSON) and a backfill from `appearances` whose title matches a release.

### release_sync_runs, release_date_history, external_api_usage

Migration 14, used by the sync failsafes:

- **release_sync_runs**: one row per movie or comic sync (`kind`, `status` running/success/partial/failed/skipped/abandoned, counts, `messages` JSONB). A unique partial index on `(kind) WHERE status = 'running'` is the run lock; a run still `running` after 2 hours is marked `abandoned` by the next one.
- **release_date_history**: `(release_id, old_date, new_date, source, changed_at)`, written when a sync moves a date; the API exposes the latest as `previous_date`.
- **external_api_usage**: `(service, day, calls)`, PK `(service, day)`, for the OMDb daily budget.

### Release data flow

```
data/releases/movies.toml ─┐                          ┌─ OMDb (?i=<imdb id>, key on server)
                            ├─► ReleaseSyncService ───┤
data/releases/comics/*.json ┘     │  upsert, tag,     └─ daily budget, retries, breaker
                                  │  history, stale
                                  ▼
                       releases ◄── release_characters ──► characters
                                  ▲
           GET /api/v1/releases ──┘  (calendar reads Postgres only)
```

### migrations (framework)

Maintained by Laravel-Rust: one row per applied migration (`migration`, `batch`). Don't edit by hand.

## Relationships

| Relationship | Cardinality | Foreign Key |
|-------------|-------------|-------------|
| users → characters (via favorites) | Many-to-Many | `favorites.user_id` → `users.id`, `favorites.character_id` → `characters.id` |
| users → custom_rosters | One-to-Many | `custom_rosters.user_id` → `users.id` |
| teams → characters | One-to-Many | `characters.affiliation_id` → `teams.id` |
| characters → powers | Many-to-Many | `character_powers.character_id` → `characters.id`, `character_powers.power_id` → `powers.id` |
| characters → appearances | One-to-Many | `appearances.character_id` → `characters.id` |
| custom_rosters → characters (via roster_characters) | Many-to-Many | `roster_characters.roster_id` → `custom_rosters.id`, `roster_characters.character_id` → `characters.id` |

## Constraints

### Check Constraints

| Table | Column | Constraint |
|-------|--------|-----------|
| `users` | `role` | `CHECK (role IN ('admin', 'moderator', 'user'))` |
| `characters` | `alignment` | `CHECK (alignment IN ('hero', 'villain', 'anti_hero'))` |
| `characters` | `status` | `CHECK (status IN ('active', 'retired', 'deceased'))` |
| `powers` | `category` | `CHECK (category IN ('physical', 'energy', 'mental', 'cosmic', 'tech'))` |
| `appearances` | `media_type` | `CHECK (media_type IN ('comic', 'film', 'tv', 'game'))` |

### Cascade Rules

| Relationship | On Delete | Behavior |
|-------------|-----------|----------|
| teams → characters | SET NULL | Characters keep their data, affiliation set to NULL |
| characters → character_powers | CASCADE | Character-power associations deleted |
| characters → appearances | CASCADE | Appearances deleted |
| characters → favorites | CASCADE | Favorite entries deleted |
| characters → roster_characters | CASCADE | Roster-character associations deleted |
| users → favorites | CASCADE | Favorite entries deleted |
| users → custom_rosters | CASCADE | Rosters deleted |
| powers → character_powers | CASCADE | Character-power associations deleted |
| custom_rosters → roster_characters | CASCADE | Roster-character associations deleted |

## Seed Data

The application seeds the following data on first migration:

| Entity | Count | Examples |
|--------|-------|---------|
| Teams | 3 | Avengers, X-Men, Guardians of the Galaxy |
| Powers | 8 | Super Strength, Flight, Energy Blast, Telepathy, Cosmic Awareness, Genius Intellect, Durability, Web-Slinging |
| Characters | 12 | Spider-Man, Iron Man, Captain America, Thor, Thanos, Wolverine, Storm, Deadpool, Star-Lord, Gamora, Green Goblin, Loki |
| Appearances | 12 | Various comics, films, TV shows |
| Character-Power Associations | 24 | Links characters to their powers |
| Users | 1 | admin@marvel-app.example.com (admin role) |
| Favorites | 2 | Admin's favorites (Spider-Man, Iron Man) |
| Custom Rosters | 1 | "My Hero Team" with 4 characters |

## UUID Generation

All primary keys use `gen_random_uuid()` (PostgreSQL's `pg_random_uuid()` function), which generates UUID v4. The `uuid-ossp` extension is required for this function.

## Trigram Index

The `pg_trgm` extension is used to create a GIN trigram index on `characters.alias`, enabling efficient fuzzy text search:

```sql
CREATE INDEX idx_characters_alias_trgm ON characters USING gin(alias gin_trgm_ops);
```
