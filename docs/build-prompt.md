# Build Prompt: Marvel Character Manager

> **How to use this file.** Give everything below the line to a coding agent in an empty directory. It specifies the whole application (a Rust workspace with a Laravel-Rust API, a Dioxus web/desktop frontend and a CLI) well enough to rebuild it from scratch. Work through [Part 11](#11-build-order-and-verification-gates) phase by phase and do not start a phase until the previous gate passes.

---

## 1. Role and Goal

You are a senior Rust engineer. Build **Marvel Character Manager**: an app for browsing and curating Marvel characters, teams, powers and appearances, with user accounts, favorites and custom rosters, and import of characters (with portraits and power stats) from [SuperheroAPI](https://superheroapi.com/).

**Done means:**

1. `just ci` passes (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`).
2. `just docker-up` brings up PostgreSQL, the API (which migrates itself on start) and the nginx-served web frontend, and `curl http://localhost:8080/api/v1/health` returns `{"status":"ok","version":"0.1.0"}`.
3. In the web app (`just dev-app-web`, port 3000) and the desktop app (`just dev-app`), a user can register, sign in, import a character through the command palette, favorite it, add it to a roster, undo a removal, switch theme and sign out.
4. `just e2e` passes against a running server.

## 2. Fixed Constraints

### 2.1 Toolchain and versions (pin exactly)

| Item | Version |
|------|---------|
| Rust | 1.100.1 (`rust-version` in the workspace) |
| Workspace edition | 2021; **`marvel-api` and `marvel-infrastructure` use edition 2024** (required by Laravel-Rust) |
| `laravel-rust` | 0.3.0, feature `database-postgres` (imported as `laravel`) |
| `dioxus` | 0.8.0-alpha.4, features `logger`, `hooks` (+ `router`, `asset` in the app) |
| `dioxus-desktop`, `dioxus-router`, `manganis` | 0.8.0-alpha.4 |
| `dioxus-cli` (`dx`) | 0.8.0-alpha.4 (`cargo binstall dioxus-cli@0.8.0-alpha.4`) |
| PostgreSQL | 16 |
| Others | `thiserror 2.0.21`, `serde 1.0.229` (derive), `serde_json 1.0.156`, `uuid 1.29.0` (v4, v7, serde, js), `chrono 0.4.45` (serde), `tracing 0.1.44`, `tracing-subscriber 0.3.23` (env-filter, json, fmt), `tokio 1.54.1` (full), `async-trait 0.1.92`, `dashmap 6.2.1`, `rand 0.10`, `moka 0.12.16` (future), `argon2 0.6.0`, `jsonwebtoken 12.0.0` (aws_lc_rs), `ml-dsa 0.1`, `slh-dsa 0.2`, `ml-kem 0.3` (getrandom), `base64 0.23.1`, `config 0.15.27`, `dotenvy 0.15.7`, `reqwest 0.13.5` (json, gzip, brotli, rustls), `clap 4.6.7` (derive, env), `sha2 0.10` |

Release profile: `lto = true`, `codegen-units = 1`, `panic = "abort"`, dependencies at `opt-level = 3`; dev profile `opt-level = 1`.

### 2.2 Architecture rules

1. Layers: `marvel-core` → `marvel-domain` → `marvel-application` → `marvel-infrastructure` → `marvel-api`.
2. **Application never imports infrastructure.** Application defines traits (repositories, password hasher, token service, external API client, cache); infrastructure implements them.
3. Domain is pure Rust: no database, HTTP or framework crates.
4. Cross-crate types live in core or domain. `marvel-app` and `marvel-cli` are standalone HTTP clients with their own types; they do not depend on other workspace crates.

### 2.3 Code style

`rustfmt` defaults; no comments unless logic needs them; `tracing` for logs; `thiserror` for error types; `async_trait` for async trait methods; inline `#[cfg(test)]` unit tests in every module with logic; conventional commits.

### 2.4 Security rules

- Never commit real secrets. `.env.example`, `config/*.toml` and `docker-compose.yml` contain **placeholders only** (`<your SuperheroAPI token>`, a zero `APP_KEY`, a dummy JWT secret).
- Registration always creates role `user`; the request body has no role.
- Passwords: Argon2id; 8–128 characters with an uppercase letter, a lowercase letter and a digit.

### 2.5 Non-goals (do not build)

RBAC enforcement in handlers, Redis, ACME/TLS inside the API, server-side sessions, image upload, GraphQL.

## 3. Architecture

### 3.1 Workspace layout

```
Cargo.toml  justfile  .env.example  AGENTS.md  LICENSE
config/            default.toml development.toml production.toml test.toml
migrations/        20240101000000_….rs … 20240101000011_….rs   (embedded in marvel-api)
crates/
  marvel-core/            errors, Id/Timestamp/Paginated, constants
  marvel-domain/          entities, value objects, enums
  marvel-application/     services, DTOs, queries, validation, traits, external API types
  marvel-infrastructure/  Postgres repos (laravel::db), PQC tokens, Argon2, caches, config, SuperheroAPI client
  marvel-api/             Laravel-Rust app: bootstrap, routes, handlers, middleware, extractors, state
  marvel-app/             Dioxus web + desktop UI
  marvel-cli/             clap CLI that calls the API
installer/docker/  Dockerfile  Dockerfile.frontend  docker-compose.yml
installer/systemd/ marvel-api.service
installer/         install.sh  uninstall.sh
test/              conftest.rs  fixtures/*.json  integration/*.rs  e2e/api_flows.py  e2e/sync_flows.py
docs/
```

### 3.2 Request flow

```
HTTP → Laravel-Rust server (prefix /api/v1)
     → rate_limit_middleware (global, per client IP)
     → router (routes/api.rs)
     → auth_middleware (protected group: verify PQC token, reject revoked, insert AuthUser)
     → handler (Inject<AppState>, Params, Query, Json)
     → service (marvel-application) → repository trait
     → Postgres repository (laravel::db::connection("default"))
     → JSON response, or AppError rendered as {"error":{code,message,details}}
```

### 3.3 State

`AppState` (registered as a Laravel-Rust singleton) holds: `config: AppConfig`, `database: Arc<Database>`, `cache: Arc<MokaCache>`, and services `auth_service`, `character_service`, `team_service`, `power_service`, `appearance_service`, `favorite_service`, `roster_service`, `sync_service`.

## 4. Domain Specification

### 4.1 `marvel-core`

- `constants.rs`: `MAX_PAGE_SIZE = 100`, `DEFAULT_PAGE_SIZE = 20` (plus `_I32` twins), `TOKEN_EXPIRY_SECONDS = 3600`, `REFRESH_TOKEN_EXPIRY_SECONDS = 604800`, `MAX_ALIAS_LENGTH`/`MAX_REAL_NAME_LENGTH`/`MAX_TEAM_NAME_LENGTH`/`MAX_POWER_NAME_LENGTH`/`MAX_ROSTER_NAME_LENGTH = 100`, `MIN_PASSWORD_LENGTH = 8`, `MAX_PASSWORD_LENGTH = 128`, Argon2 `65536/3/4`, `CACHE_TTL_SECONDS = 300`, `CACHE_MAX_CAPACITY = 10000`, `API_VERSION = "v1"`, `API_BASE = "/api/v1"`, server/db/rate-limit/log defaults, `PQC_ALGORITHM_ML_DSA = "ml-dsa"`, `PQC_ALGORITHM_SLH_DSA = "slh-dsa"`, and error codes `BAD_REQUEST, NOT_FOUND, VALIDATION_ERROR, UNAUTHORIZED, FORBIDDEN, CONFLICT, RATE_LIMITED, INTERNAL_ERROR`.
- `types.rs`:
  - `Id(Uuid)`: `new()` (v4), `from_uuid`, `nil`, `as_uuid`, `as_str`, `Default`, `From<Uuid>`, `FromStr`, `Display`, serde.
  - `Timestamp { created_at, updated_at }` (`DateTime<Utc>`): `now()`, `touch()`.
  - `Paginated<T> { data, page, limit, total }`: `new`, `total_pages` (0 when limit is 0), `has_next`, `has_prev`, `map`.
  - `Layer { Presentation, Application, Data }`.
- `error.rs`:
  - `ErrorCategory { NotFound, ValidationError, Unauthorized, Forbidden, Conflict, RateLimited, Internal }`, with `Display` as the code strings above and `status_code()` 404/400/401/403/409/429/500.
  - `AppError` (thiserror) with variants `Category{category,message,details}`, `NotFound`, `Validation`, `ValidationDetailed{message,details}`, `Unauthorized`, `Forbidden`, `Conflict`, `RateLimited`, `Internal`, `Database`, `Cache`, `Auth`, `Serialization`, `External`. Methods: `category()` (Database/Cache/Serialization/External map to Internal, Auth to Unauthorized), `status_code()`, `details()`, and a snake_case constructor per variant.
  - `ErrorDetail { field, message }` and `AppResult<T>`.

### 4.2 `marvel-domain`

**Enums** (serde lowercase; `as_str`, `Display`, `FromStr` accepting alternate spellings; `Default`):

| Enum | Values (default first) |
|------|------------------------|
| `Role` | `User` (default), `Moderator`, `Admin`; `is_admin()`, `is_moderator_or_above()` |
| `Alignment` | `Hero`, `Villain`, `AntiHero` (`anti_hero`) |
| `Status` | `Active`, `Retired`, `Deceased` |
| `MediaType` | `Comic`, `Film`, `Tv`, `Game` |
| `PowerCategory` | `Physical`, `Energy`, `Mental`, `Cosmic`, `Tech` |

**Value objects** (newtype over `String`; `new() -> Result<Self, String>`, `as_str`, `Deref`, `Display`, `AsRef<str>`, `TryFrom<String|&str>`):

- `Alias` and `RealName`: trimmed, non-empty, at most 100 characters.
- `Email`: trimmed and lowercased; must contain `@`; local part 1–64 characters without leading or trailing dots; domain contains a `.`; no `..`; at most 254 characters.

**Entities** (`Debug, Clone, Serialize, Deserialize`; `new()`, `with_id()`; mutators call `timestamps.touch()`):

| Entity | Fields | Extra methods |
|--------|--------|---------------|
| `Character` | `id, alias: Alias, real_name: RealName, description, alignment, status, affiliation_id: Option<Id>, image_url: Option<String>, external_id: Option<String>, timestamps` | `with_media(image_url, external_id)`, `update_image`, `update_affiliation`, `update_status`, `update_alignment`, `add_description` |
| `User` | `id, email: Email, password_hash, role, timestamps` | `update_email`, `update_role`, `update_password_hash`, `is_admin`, `is_moderator_or_above` |
| `Team` | `id, name, description, timestamps` | `update_name`, `update_description` |
| `Power` | `id, name, description, category, timestamps` | `update_name`, `update_description`, `update_category` |
| `Appearance` | `id, character_id, title, media_type, release_date: Option<NaiveDate>, created_at: Timestamp` | `update_title`, `update_media_type`, `update_release_date` |
| `Favorite` | `user_id, character_id, created_at` | `with_created_at` |
| `CustomRoster` | `id, user_id, name, timestamps` | `update_name`, `add_character() -> RosterCharacter` |
| `RosterCharacter` | `roster_id, character_id` | |

### 4.3 Database schema

Each migration is `migrations/<timestamp>_<name>.rs` with this exact shape:

```rust
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
-- SQL here
"##;
```

They are embedded in `marvel-api` by `laravel::db::migrations!(pub fn migrations = "../../migrations");` and only run forward. The framework records applied migrations in a `migrations` table.

```sql
-- 000000_create_users_table
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'user' CHECK (role IN ('admin', 'moderator', 'user')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_users_role ON users(role);

-- 000001_create_teams_table
CREATE TABLE teams (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 000002_create_characters_table
CREATE TABLE characters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    alias TEXT NOT NULL,
    real_name TEXT NOT NULL,
    description TEXT,
    alignment TEXT NOT NULL CHECK (alignment IN ('hero', 'villain', 'anti_hero')),
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired', 'deceased')),
    affiliation_id UUID REFERENCES teams(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_characters_affiliation ON characters(affiliation_id);
CREATE INDEX idx_characters_alignment ON characters(alignment);
CREATE INDEX idx_characters_status ON characters(status);
CREATE INDEX idx_characters_alias_trgm ON characters USING gin(alias gin_trgm_ops);

-- 000003_create_powers_table
CREATE TABLE powers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    description TEXT,
    category TEXT NOT NULL CHECK (category IN ('physical', 'energy', 'mental', 'cosmic', 'tech')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- 000004_create_character_powers_table
CREATE TABLE character_powers (
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    power_id UUID NOT NULL REFERENCES powers(id) ON DELETE CASCADE,
    PRIMARY KEY (character_id, power_id)
);

-- 000005_create_appearances_table
CREATE TABLE appearances (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    media_type TEXT NOT NULL CHECK (media_type IN ('comic', 'film', 'tv', 'game')),
    release_date DATE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_appearances_character ON appearances(character_id);
CREATE INDEX idx_appearances_media_type ON appearances(media_type);

-- 000006_create_favorites_table
CREATE TABLE favorites (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, character_id)
);
CREATE INDEX idx_favorites_user ON favorites(user_id);
CREATE INDEX idx_favorites_character ON favorites(character_id);

-- 000007_create_custom_rosters_table
CREATE TABLE custom_rosters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_rosters_user ON custom_rosters(user_id);

-- 000008_create_roster_characters_table
CREATE TABLE roster_characters (
    roster_id UUID NOT NULL REFERENCES custom_rosters(id) ON DELETE CASCADE,
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    PRIMARY KEY (roster_id, character_id)
);

-- 000009_seed_data  (see 4.4)

-- 000010_add_character_image_and_external_id
ALTER TABLE characters ADD COLUMN image_url TEXT;
ALTER TABLE characters ADD COLUMN external_id TEXT;
CREATE UNIQUE INDEX idx_characters_external_id ON characters(external_id) WHERE external_id IS NOT NULL;

-- 000011_create_revoked_tokens_table
CREATE TABLE revoked_tokens (
    token_hash TEXT PRIMARY KEY,
    expires_at BIGINT NOT NULL,
    revoked_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_revoked_tokens_expires_at ON revoked_tokens(expires_at);
```

### 4.4 Seed data (`000009_seed_data`)

Insert with `gen_random_uuid()`, resolving foreign keys by name through CTEs:

- **Teams**: Avengers ("Earth's mightiest heroes"), X-Men ("Mutant superhero team"), Guardians of the Galaxy ("Intergalactic superhero team").
- **Powers**: Super Strength, Flight, Durability, Web-Slinging (physical); Energy Blast (energy); Telepathy, Genius Intellect (mental); Cosmic Awareness (cosmic).
- **Characters** (alias / real name / alignment / status / team): Spider-Man / Peter Parker / hero / active / Avengers; Iron Man / Tony Stark / hero / deceased / Avengers; Captain America / Steve Rogers / hero / active / Avengers; Thor / Thor Odinson / hero / active / Avengers; Thanos / Thanos / villain / active / –; Wolverine / Logan / hero / active / X-Men; Storm / Ororo Munroe / hero / active / X-Men; Deadpool / Wade Wilson / anti_hero / active / –; Star-Lord / Peter Quill / hero / active / Guardians; Gamora / Gamora / hero / active / Guardians; Green Goblin / Norman Osborn / villain / active / –; Loki / Loki / villain / active / –. Give each a one-line description.
- **12 appearances** across comics, films and TV (e.g. *The Amazing Spider-Man*, *The Infinity Gauntlet*), character-power links, **1 admin** `admin@marvel-app.example.com` with a placeholder Argon2id hash (no known password), **2 favorites** for the admin (Spider-Man, Iron Man), and **1 roster** "My Hero Team" with Spider-Man, Iron Man, Captain America and Thor.

## 5. Application Layer (`marvel-application`)

### 5.1 Traits

- `CharacterRepository`: `find_by_id`, `find_by_external_id`, `find_all(page, limit, &CharacterFilter)`, `search(&CharacterQuery)`, `find_by_team`, `find_by_power`, `save` (upsert), `delete`, `count_powers`, `count_appearances`, `find_powers_for_character`, `find_summaries(&[Id])`, `find_team_summary`, `assign_power`, `unassign_power`, `replace_powers`.
- `TeamRepository`: `find_by_id`, `find_all`, `find_by_name`, `save`, `delete`, `count_characters`, `find_characters`.
- `PowerRepository`: `find_by_id`, `find_all`, `find_by_category`, `save`, `delete`, `count_characters`, `assign_to_character`, `unassign_from_character`, `find_by_character`.
- `AppearanceRepository`: `find_by_id`, `find_by_character`, `save`, `delete`.
- `UserRepository`: `find_by_id`, `find_by_email`, `save`, `delete`.
- `FavoriteRepository`: `find_by_user`, `find_by_user_and_character`, `save`, `delete`, `delete_by_user`.
- `RosterRepository`: `find_by_id`, `find_by_user`, `save`, `delete`, `add_character`, `remove_character`, `find_characters`, `find_roster_characters`.
- `RevokedTokenRepository`: `revoke(token, expires_at)`, `is_revoked(token)`.
- `PasswordHasher`: `hash`, `verify`. `TokenService`: `generate_access_token(user_id, email, role)`, `generate_refresh_token`, `validate_access_token`, `validate_refresh_token`, `revoke_token`.
- `Cache`: `get`, `set(key, value, ttl)`, `evict`, `clear_pattern`, `clear_all`. `SessionStore` (trait only, unused).
- `ExternalApiClient`: `fetch_character(id)`, `search_characters(query)`, returning `SuperheroCharacter { id, name, powerstats: PowerStats{intelligence,strength,speed,durability,power,combat}, biography, appearance, work, image }`.
- `RepositoryError { NotFound, Database(String), … }`, convertible into `AppError`.

### 5.2 DTOs (serde)

| DTO | Fields |
|-----|--------|
| `CreateCharacterRequest` / `UpdateCharacterRequest` | `alias, real_name, description?, alignment, status, affiliation_id?, power_ids: Vec<Id>` |
| `CharacterResponse` | `id, alias, real_name, description?, alignment, status, affiliation?: TeamSummary{id,name}, powers: Vec<PowerSummary{id,name,category}>, appearances_count, image_url?, created_at, updated_at` |
| `CharacterSummary` | `id, alias, real_name, alignment, status, image_url?` |
| `Create/UpdateTeamRequest` · `TeamResponse` | `name, description?` · `+ id, characters_count, created_at, updated_at` |
| `Create/UpdatePowerRequest` · `PowerResponse` | `name, description?, category` · `+ id, characters_count, created_at, updated_at` |
| `Create/UpdateAppearanceRequest` · `AppearanceResponse` | `title, media_type, release_date?` · `+ id, character_id, created_at` |
| `RegisterRequest` · `RegisterResponse` | `email, password` · `id, email, role, created_at` |
| `LoginRequest` · `LoginResponse` | `email, password` · `access_token, refresh_token, expires_in, user: UserSummary{id,email,role}` |
| `RefreshRequest` · `RefreshResponse` | `refresh_token` · `access_token, expires_in` |
| `FavoriteResponse` | `user_id, character_id, character?: CharacterSummary, created_at` |
| `Create/UpdateRosterRequest` · `RosterResponse` | `name` · `id, user_id, name, characters: Vec<CharacterSummary>, created_at, updated_at` |
| `AddRosterCharacterRequest` | `character_id` |
| `DeleteResponse` · `BooleanResponse` | `deleted` · `success` |

Queries: `CharacterFilter { team_id?, power_id?, alignment?, media_type?, search? }`, `CharacterQuery`, `TeamQuery`, `PowerQuery`, `AppearanceQuery`, `RosterQuery`.

### 5.3 Validation (`validation.rs`)

Name validators (non-empty, ≤ 100), password rules (2.4), email via `Email::new`, pagination clamping (page ≥ 1, 1 ≤ limit ≤ 100). Return `AppError::validation[_detailed]`.

### 5.4 Services

| Service | Methods and rules |
|---------|-------------------|
| `AuthService` | `register` (409 if email exists; role always `User`), `login` (401 on bad credentials; returns both tokens), `refresh` (reject revoked or invalid refresh tokens), `verify_token` (reject revoked; returns the user), `logout(access, refresh?)` (stores SHA-256 hashes with their `exp`) |
| `CharacterService` | `get_by_id`, `list(page, limit, &filter)`, `create`, `update` (replaces powers), `delete` |
| `TeamService` / `PowerService` | CRUD; power `find_by_character` |
| `AppearanceService` | `get_by_id`, `list_by_character`, `create`, `update`, `delete` |
| `FavoriteService` | `list_by_user`, `add` (404 for unknown character, idempotent), `remove`, `is_favorite` |
| `RosterService` | `get_by_id`, `list_by_user`, `create`, `update`, `delete`, `add_character`, `remove_character`; a user may only touch their own rosters (404 otherwise) |
| `SyncService` | `sync_character_by_id(api_id)`, `search_and_sync(query)`. Upsert by `external_id`: existing rows get alignment and `image_url` refreshed; new rows are created with `image_url` and `external_id`. Each power stat (Strength, Speed, Durability → physical; Intelligence → mental; Combat → physical; Power → energy) becomes a power named after the stat with description `Stat value: N` and is linked to the character. Failures for one search result are logged and skipped. |

## 6. Infrastructure (`marvel-infrastructure`)

| Module | Contents |
|--------|----------|
| `config/settings.rs` | `AppConfig { server{host,port,workers}, database{url,pool_size,connect_timeout}, cache{type,ttl_seconds,max_capacity,redis_url?}, auth{jwt_secret, jwt_expiry_seconds, refresh_token_expiry_seconds, argon2_*, pqc_algorithm, pqc_use_kem, pqc_signing_public_key?, pqc_signing_private_key?, pqc_kem_public_key?, pqc_kem_private_key?}, rate_limit{requests_per_minute,burst}, acme{enabled,domains,cache_dir}, logging{level,format}, external{superhero_api_token} }`, all with serde defaults. `load(env, dir)` layers `{dir}/default`, `{dir}/{env}` and `MARVEL_*` env (separator `__`). `from_env()` loads `.env`, reads `MARVEL_ENV` (default `development`) and `MARVEL_CONFIG_DIR` (default `./config`), then applies the plain overrides `DATABASE_URL`, `JWT_SECRET` and `SUPERHERO_API_TOKEN`. |
| `persistence/models.rs` | `#[laravel::model::model(table = "…")]` structs with `#[key] id: Uuid` and `laravel::time::Timestamp` for each table |
| `persistence/postgres/*_repo.rs` | One repository per trait using `laravel::db::connection("default")?.table(..).filter(col(..).eq(..)).order_by(..).limit(..).offset(..).get()/first()/count()`; map rows to domain entities; map errors to `RepositoryError::Database`. Search on alias/real name uses case-insensitive `LIKE`. |
| `persistence/postgres/revoked_token_repo.rs` | `token_hash(token)` = SHA-256 hex; insert-or-ignore; `is_revoked` checks the hash |
| `persistence/mod.rs` | `Database::new(url, pool, timeout)`, `health_check()`; a no-op `Migrator` kept for compatibility |
| `auth/argon2_hasher.rs` | Argon2id with configured params; PHC string output |
| `auth/pqc_keys.rs` | `PqcAlgorithm { MlDsa44, SlhDsaShake128f }` (`FromStr` from `ml-dsa`/`slh-dsa`, `algorithm_name()`), `PqcSigningKeys::generate(alg, use_kem)` and `from_bytes`, `decode_pem_key` |
| `auth/pqc_token_service.rs` | Tokens are `base64url(header).base64url(claims).base64url(signature)`. Header `{ "alg": "ML-DSA-44", "typ": "pqc-token" }`; claims `{ sub, email, role, typ: "access"/"refresh", exp, iat }`. Validation checks the signature, `exp` and the expected `typ`. |
| `auth/jwt_service.rs` | HS256 `TokenService`, kept but not wired |
| `cache/` | `MokaCache` (`with_default_ttl(capacity)`, `new(capacity, ttl)`) and `DashMapCache`, both implementing `Cache` |
| `external/superhero_api.rs` | `SuperheroApiClientImpl::new(token)`, base URL `https://superheroapi.com/api/{token}`, `/{id}` and `/search/{query}`; maps `response: "error"` to not-found or empty results |

Features: `default = ["moka-cache"]`, `moka-cache`, `dashmap-cache`, `offline = ["dashmap-cache"]`.

## 7. API (`marvel-api`)

### 7.1 Bootstrap and main

- `bootstrap.rs`: `DB_CONNECTION = "default"`, `API_PREFIX = "/api/v1"`, `laravel::db::migrations!(…)`, and `application(config) -> ApplicationBuilder` that:
  - copies host and port into the framework config
  - adds the `default` Postgres connection (pool size, acquire timeout)
  - sets `routing.api_prefix(API_PREFIX).api(api::routes)` and `.with_migrations(migrations())`
  - appends `rate_limit_middleware`
  - registers error rendering for `AppError`
  - registers `AppState` as a singleton built by `build_state(config, database)`
- `main.rs`: load `AppConfig::from_env()` (print and exit with failure on error), `init_tracing(level, format)`, log the bind address, then `bootstrap::application(config).booted(health-check log).run()`. The framework provides the console: running with no subcommand serves; `migrate`, `migrate:status`, `migrate:fresh`, `make:migration`, `route:list`, `key:generate` and `list` are subcommands. In production, `migrate` needs `--force`.
- `state.rs`: `build_state` wires repositories, `MokaCache`, `Argon2Hasher`, `PqcTokenService` (configured PEM keys or freshly generated, logging `No PQC signing keys configured, generating new … key pair`), `PostgresRevokedTokenRepository`, `SuperheroApiClientImpl` and all services.

### 7.2 Middleware and extractors

- `rate_limit_middleware`: a global `LazyLock` limiter, keyed by `request.ip()`, fixed 60-second window, allowing 60 + 10 requests, then `abort(429)`. Unit-test it.
- `auth_middleware(Inject<AppState>, Request, Next)`: `bearer_token()` or 401; `auth_service.verify_token`; on error log `warn!(error = %e, "rejected bearer token")` and return 401; on success insert `AuthUser { id, email, role }` into the request extensions.
- `AuthUser` extractor with `is_admin()` and `is_moderator_or_above()`; `#[laravel::query]` structs `CharacterListQuery` (page, limit default 20 capped at 100, team_id, power_id, alignment, media_type, search) and a generic pagination query.
- `middleware::init_tracing(level, format)`: JSON or pretty `tracing-subscriber` with an env filter.

### 7.3 Errors

`handlers/error.rs`: `ErrorResponse { error: { code, message, details: [{field, message}] } }`, where `code` is the `ErrorCategory` string. Provide `api_error(e) -> laravel::Error` with the right status, `decode_body<T>(serde_json::Value)` (400 `VALIDATION_ERROR` "invalid request body: …"), and `register(errors)` to render `AppError`.

### 7.4 Routes (all under `/api/v1`)

| Method | Path | Auth | Handler → Response |
|--------|------|------|--------------------|
| GET | `/health` | – | `{status:"ok", version:"0.1.0"}` |
| POST | `/auth/register` | – | 201 `RegisterResponse`; 409 duplicate; 400 bad body |
| POST | `/auth/login` | – | `LoginResponse`; 401 bad credentials |
| POST | `/auth/refresh` | – | `RefreshResponse`; 401 invalid or revoked |
| POST | `/auth/logout` | bearer (read in handler) | `{success:true}`; optional body `{refresh_token}` |
| GET | `/characters` | ✓ | `Paginated<CharacterResponse>` with filters |
| **POST** | **`/characters`** | ✓ | **201 `CharacterResponse`** (call `CharacterService::create`; this route was missing in the original build and should exist) |
| GET/PUT/DELETE | `/characters/{id}` | ✓ | `CharacterResponse` / `CharacterResponse` / `DeleteResponse` |
| GET | `/characters/{id}/powers` | ✓ | `Vec<PowerSummary>` |
| GET/POST | `/characters/{character_id}/appearances` | ✓ | list / 201 create |
| GET/PUT/DELETE | `/appearances/{id}` | ✓ | `AppearanceResponse` / … / `DeleteResponse` |
| GET/POST | `/teams` | ✓ | `Paginated<TeamResponse>` (supports `search`) / 201 |
| GET/PUT/DELETE | `/teams/{id}` | ✓ | |
| GET/POST | `/powers` | ✓ | `Paginated<PowerResponse>` (supports `category`) / 201 |
| GET/PUT/DELETE | `/powers/{id}` | ✓ | |
| GET | `/favorites` | ✓ | `Paginated<FavoriteResponse>` for the caller |
| POST/DELETE | `/favorites/{character_id}` | ✓ | add / remove |
| GET/POST | `/rosters` | ✓ | caller's rosters / 201 create |
| GET/PUT/DELETE | `/rosters/{id}` | ✓ | owner only |
| POST | `/rosters/{id}/characters` | ✓ | body `{character_id}` |
| DELETE | `/rosters/{id}/characters/{character_id}` | ✓ | |
| GET | `/sync/id/{id}` | ✓ | `CharacterResponse` |
| GET | `/sync/search?q=` | ✓ | `Vec<CharacterResponse>` |

Handlers take `Inject<AppState>`, `Params<Id>`, `Query<…>`, `Json<serde_json::Value>` (decoded with `decode_body`) and the `AuthUser` from extensions, and return `Json`/`Created`. Register protected routes with `route.middleware(auth_middleware).group(protected)`. Don't add CORS middleware unless cross-origin calls fail with the framework defaults; if needed, allow `GET, POST, PUT, DELETE, OPTIONS` and `Content-Type, Authorization`, without credentials.

### 7.5 API tests

`crates/marvel-api/tests/transformation.rs`: build the app with `bootstrap::application(AppConfig::load("test", "<manifest>/../../config")).create()` and use `#[laravel::test(app = create)]` to assert, for example, that `/api/v1/health` is public and returns `status: ok`, and that protected routes return 401 without a token.

## 8. Frontend (`marvel-app`)

### 8.1 Crate setup

- Features: `default = ["web"]`, `web = ["dioxus/web"]`, `desktop = ["dioxus/desktop", "dioxus-desktop"]`, `ssr = ["dioxus/fullstack"]`.
- wasm32 deps: `console_error_panic_hook`, `reqwest` (no default features, `json`), `web-sys` (`Window`, `Storage`, `MediaQueryList`, `MediaQueryListEvent`). Native: workspace `reqwest`.
- `main.rs`: panic hook on wasm; `dioxus::LaunchBuilder::new().launch(App)` on desktop, `dioxus::launch(App)` otherwise.
- `dioxus.config.json` includes `src` and `assets`. **Always run through `dx`** (`dx serve --platform web --port 3000`, `dx serve --platform desktop`, `dx bundle`), because `cargo run` skips asset bundling.
- API base URL: `option_env!("MARVEL_API_URL").unwrap_or("http://localhost:8080")`, fixed at compile time.

### 8.2 App shell

```rust
static MAIN_CSS: Asset = asset!("/assets/css/main.css", AssetOptions::css().with_preload(true));

#[component]
pub fn App() -> Element {
    rsx! {
        AppStylesheet {}            // document::Stylesheet { href: MAIN_CSS }
        UIStoreProvider { AuthStoreProvider { ToastProvider { LibraryProvider {
            Router::<Route> {}
            ToastViewport {}
        } } } }
    }
}
```

Providers create their state with `util::use_root_signal` (`Signal::new_in_scope(init(), ScopeId::ROOT)`), **not** `use_signal`, so state survives route changes.

Routes: `/` (redirects to characters or login), `/login`, `/register`, `/characters`, `/characters/:id`, `/teams`, `/teams/:id`, `/powers`, `/favorites`, `/rosters`, `/rosters/:id`. Protected pages are wrapped in `RequireAuth`.

### 8.3 Stores and API client

- `api/client.rs`: an `ApiClient { base_url, token }` with typed methods for every route in 7.4 (`health`, `login`, `register`, `logout`, `refresh`, `list/search/get/create/update/delete_character`, `search_teams`, `sync_search`, teams, powers, favorites, rosters). It decodes `{error:{code,message}}` into user-facing messages and flags 401s.
- `api/types.rs`: frontend copies of the DTOs.
- `AuthStore`: token in `localStorage["marvel_auth_token"]` (memory on desktop), claims decoded client-side (`util::decode_token_claims`), `is_authenticated`, login, logout (calls the API, then clears).
- `UIStore`: theme (`light`/`dark`; first from `prefers-color-scheme`, then `localStorage["marvel_theme_mode"]`, applied as `data-theme` on `<html>`), palette open, shortcuts open.
- `ToastStore`: info/success/error toasts with auto-dismiss (errors last longer) and `add_with_undo(message, UndoAction, 5000ms)`.
- `LibraryStore`: favorites set, favorite items and rosters loaded once after login, with optimistic updates and **undo**. `UndoAction::{RestoreRoster, RestoreCharacter, ReAddRosterMember, RestoreFavorite}`. Deletes of characters and rosters hide the item, wait 5 s, and only then call the API, unless undone. A 401 anywhere logs the user out.

### 8.4 Pages and components

| Area | Behaviour |
|------|-----------|
| Header | Brand mark, nav (Characters, Teams, Powers, Favorites, Rosters), Search button (⌘K), theme toggle (moon/sun, `type="button"` so it never submits a form), `?` help, avatar initial, Sign out. On narrow screens the nav becomes a scrollable tab bar. |
| Command palette | Opens with ⌘K/Ctrl K or `/`. Groups: **Characters**, **Teams**, **Rosters** (local matches), **Go to** (with `g c` hints), **Actions** (Switch theme, Keyboard shortcuts), **Superhero API** ("Search the Superhero API for "q"", which calls `/sync/search`, shows *Asking the Superhero API…*, then imports and navigates). Arrow keys, Enter and Esc work. |
| Shortcuts help | `?` opens a dialog listing ⌘K, /, ?, Esc, `g c/t/p/f/r`, ↑↓↵. Global key handler for `g` + letter sequences. |
| Characters gallery | Title with count ("19 characters in your universe"), Search everything button, *Filter by name*, All/Heroes/Villains/Anti-heroes segmented control, portrait cards (`Avatar`: image or initials on a colour derived from the name), alignment chip, ♥ and + buttons, skeletons while loading, empty state. |
| Character detail | Blurred portrait banner, chips (alignment, status), alias, real name, buttons Favorite / + Add to roster / Edit (modal `CharacterForm`) / Delete (undo toast); About; stat tiles (real name, appearances, powers); **Power Stats** bars for powers where `util::is_stat_power(name)` (value parsed from `Stat value: N`); Team panel; In your rosters panel. |
| Teams | List cards with member counts; detail page with a Members grid. |
| Powers | List with category. |
| Favorites | Grid of favorites; removing offers undo; empty state "No favorites yet" with a hint. |
| Rosters | Create by name; detail page with click-to-rename title, Quick add, Remove (undo), Delete roster (undo). |
| Auth | Login and register forms with validation messages; redirect to Characters on success. |
| Common | `Button`, `Input`, `Modal`, `Toast`/`ToastViewport`, `Skeleton`, `Spinner`, `EmptyState`, `Pagination`, `Collapsible`, `TabBar`, `ThemeSwitcher`, `Avatar`, `RequireAuth`. |

### 8.5 Styling

One bundled stylesheet `assets/css/main.css` (import-free, so web and desktop render the same), organised from token files: `tokens/{colors,typography,spacing,shadows,border-radius}.css`, `base/{reset,globals}.css`, `layout/{header,sidebar,footer}.css`, `components/*.css`, `utilities.css`. Use dark and light themes through CSS custom properties on `[data-theme]`. Toasts sit above modals (z-index). Keep it responsive: a 5-column gallery on desktop, 2 columns on mobile.

## 9. CLI (`marvel-cli`)

clap derive; global flags `--api-url` (default `http://localhost:8080`), `--log-level` (default `info`), `--catalog` (default `marvel_characters.json`).

| Command | Behaviour |
|---------|-----------|
| `login -e EMAIL -p PASSWORD` | POST `/auth/login`; save tokens to `<config_dir>/marvel-cli/auth.json` |
| `logout` | POST `/auth/logout`, delete the token file |
| `whoami` | Print the stored user |
| `sync -i ID` | GET `/sync/id/{id}`; print the character |
| `search -q QUERY` | GET `/sync/search?q=`; print the results |
| `sync-all [-l LIMIT] [--delay-seconds N]` | Sync every ID in the bundled catalog (`assets/marvel_characters.json`), at most LIMIT (0 = all), sleeping N seconds (default 1) between calls |
| `list [-p PAGE] [-l LIMIT] [--search S]` | GET `/characters`; print a table |

Unit-test response deserialization.

## 10. Configuration, Packaging and Tooling

### 10.1 Config files

- `config/default.toml`: every section, with the defaults from 6 plus `[laravel] app_key = "base64:AAAA…=", app_url, app_host, app_port`.
- `development.toml`: workers 8, pool 20, `logging.level = "debug"`, `format = "pretty"`.
- `production.toml`: workers 8, pool 20, `jwt_expiry_seconds = 1800`, rate limit 120, `acme.enabled = true` with a cache directory, JSON logs, empty token.
- `test.toml`: port 0, test app key, `marvel_test` database, pool 5, test JWT secret, error-level pretty logs.

`.env.example`: every `MARVEL_*` variable, `APP_KEY/APP_URL/APP_HOST/APP_PORT`, and a **placeholder** SuperheroAPI token.

### 10.2 Docker

- `installer/docker/Dockerfile`: `rust:latest` builder (`pkg-config libssl-dev`, `cargo build --release -p marvel-api`), then `ubuntu:24.04` with `ca-certificates`, `EXPOSE 8080`, `CMD ["marvel-api"]`.
- `installer/docker/Dockerfile.frontend`: `rust:latest` with `wasm32-unknown-unknown` and `cargo install dioxus-cli --version 0.8.0-alpha.4`, `dx bundle -p marvel-app --platform web --out-dir /app/dist`, then `nginx:alpine` serving `/app/dist/public`.
- `installer/docker/docker-compose.yml`:
  - `postgres:16` with user, password and database `marvel`, port 5432, volume `postgres_data`, and a `pg_isready` healthcheck. **No** initdb migration mount.
  - `api`: built from the Dockerfile, with `command: ["sh", "-c", "marvel-api migrate --force && exec marvel-api"]`, port 8080, env `DATABASE_URL`, `MARVEL_DATABASE__URL`, `MARVEL_ENV`, `APP_*`, a placeholder `SUPERHERO_API_TOKEN`, and `depends_on: postgres: condition: service_healthy`.
  - `frontend`: nginx on `8081:80`, depends on `api`.

### 10.3 Systemd and installer

`marvel-api.service` (user `marvel`, `WorkingDirectory=/opt/marvel`, `ExecStart=/usr/local/bin/marvel-api`, `Restart=always`, `Environment=MARVEL_ENV=production`, `MARVEL_CONFIG_DIR=/opt/marvel/config`, `MARVEL_DATABASE__URL=…`). `install.sh` creates the user, copies the binaries and config, and installs the unit; `uninstall.sh` reverses it. Document that systemd installs must run `marvel-api migrate --force` before restarting.

### 10.4 justfile

`build`, `release`, `check`, `check-all`, `test`, `test-{core,domain,application,infrastructure,api}`, `fmt`, `fmt-check`, `clippy`, `clippy-all`, `dev-api`, `dev-api-watch`, `dev-app` (`dx serve --platform desktop -p marvel-app`), `dev-app-web` (`dx serve --platform web -p marvel-app --port 3000`), `dev`, `cli`, `cli-build`, `cli-watch`, `migrate` (`cargo run -p marvel-api -- migrate`), `migrate-test`, `migrate-status`, `migrate-create name=…` (`make:migration`), `migrate-reset` (`migrate:fresh`), `route-list`, `e2e` (`python3 -I test/e2e/api_flows.py`), `e2e-sync`, `db-up` (compose `up -d postgres`), `docker-up`, `docker-down`, `docker-build`, `install`, `uninstall`, `offline-check`, `docs`, `ci` (fmt-check, clippy, test), `clean`, `rebuild`. Set `export MARVEL_ENV := "development"`.

### 10.5 End-to-end scripts

`test/e2e/api_flows.py` (standard library only, `MARVEL_API_URL` default `http://127.0.0.1:8080`) registers a throwaway user and checks:

- duplicate registration returns 409
- a requested `admin` role is ignored
- a bad body returns 400; a wrong password returns 401
- login, refresh, and the CRUD, favorites and rosters flows
- 404s for unknown IDs
- 401 without a token
- after logout, the old token and the refresh token are rejected

It prints PASS/FAIL per check and exits non-zero on failure. `test/e2e/sync_flows.py` checks the sync endpoints and row counts through `psql`, reading the token from `.env` and redacting it from output.

## 11. Build Order and Verification Gates

| Phase | Build | Gate (must pass before moving on) |
|-------|-------|------------------------------------|
| 1 | Workspace `Cargo.toml`, empty crates, `justfile`, `config/`, `.env.example` | `cargo check --workspace` |
| 2 | `marvel-core` | `just test-core` |
| 3 | `marvel-domain` | `just test-domain` |
| 4 | `marvel-application` (traits, DTOs, validation, services with in-memory test doubles) | `just test-application` |
| 5 | Migrations 000000–000011 and `marvel-infrastructure` | `just test-infrastructure`; with `just db-up`, `just migrate` then `just migrate-status` lists 12 migrations as ran |
| 6 | `marvel-api` (bootstrap, state, middleware, handlers, routes, API tests) | `just test-api`; `just dev-api` then `curl /api/v1/health`; `just route-list` shows every route in 7.4 |
| 7 | `test/e2e/*.py` | `just e2e` all PASS |
| 8 | `marvel-cli` | `cargo test -p marvel-cli`; `login`, `sync -i 1`, `list` work against the running API |
| 9 | `marvel-app` (shell, stores, client, pages, CSS) | `cargo check -p marvel-app` for web and `--no-default-features --features desktop`; manual walk-through of item 3 in Part 1, in `just dev-app-web` and `just dev-app` |
| 10 | Docker, systemd, installer | `just docker-up`: API logs show migrations then serving; `http://localhost:8081` loads; restarting `api` reports *No pending migrations* |
| 11 | Docs | Each guide under `docs/` matches the commands above |
| 12 | Release calendar ([Part 14](#14-release-calendar)) | Migrations 12–14 ran; `cargo test -p marvel-api --test releases --test release_sync --test release_failsafes`; `just e2e-calendar`; `/calendar` renders all six views |

## 12. Final Acceptance Checklist

- [ ] `just ci` passes with zero clippy warnings
- [ ] `just docker-up` comes up from an empty volume with schema and seed data
- [ ] Registering with `"role":"admin"` still yields `user`
- [ ] Logout revokes both tokens (`just e2e`)
- [ ] The command palette imports a character from SuperheroAPI, with portrait and power stats
- [ ] Favorite, add to roster, remove with **UNDO**, rename roster, delete roster with **UNDO**
- [ ] Theme switch persists across reloads; shortcuts `?` and `g c` work
- [ ] The desktop app is styled when started with `just dev-app`
- [ ] No real secret appears anywhere in the repository (including the OMDb key)
- [ ] `/calendar` shows Avengers: Doomsday on Dec 18 2026 and the demo comics in the week of Dec 13–19 2026, with no OMDb key configured
- [ ] Syncing Iron Man and Captain America leaves one Avengers: Endgame row with two `release_characters` tags

## 13. Known Limitations to Preserve (unless asked to fix)

These match the reference implementation; record them in `docs/planning/roadmap.md` rather than silently fixing them:

- The rate limiter is fixed at 60 + 10; the `[rate_limit]` config is not applied.
- The cache is constructed in `AppState` but not used by services; `cache.type` and `cache.ttl_seconds` are not applied; the `offline` feature selects nothing.
- `server.workers`, `acme.*` and `auth.jwt_secret` are loaded but unused.
- Without configured keys, PQC keys are regenerated on every start, which invalidates tokens.
- Expired rows in `revoked_tokens` are not purged.
- Roles are not enforced in handlers, except the release sync routes, which require `admin`.
- `test/integration/*.rs` is not part of a Cargo target.

## 14. Release Calendar

A calendar of Marvel movie and comic releases, built after the rest of the app. The full design is in `docs/planning/release-calendar.md`; the decisions are in ADR 0010.

**Data.** `data/releases/movies.toml` lists Marvel Studios films (`imdb_id`, `title`, `status` released/announced, optional `release_date_override`, `characters = [{ id = "<SuperheroAPI id>", alias = "…" }]`). Never guess an IMDb ID; verify each with OMDb `?i=`. `data/releases/comics/*.json` holds comic imports (`{"comics":[{ "id", "title", "series", "issue_number", "release_date", "foc_date", "price_cents", "is_variant", "cover_url", "creators", "characters": [{ "external_id" | "alias" }] }]}`); a bad row is skipped with `file:line: reason` and the rest imports.

**Schema.** Migration 12: `releases` and `release_characters` (Part 4 style tables, see `docs/architecture/data-model.md`). Migration 13 seeds the films and a demo comic week (Dec 13–19 2026) so the calendar works offline. Migration 14: `release_sync_runs` (run lock via a unique partial index on running rows), `release_date_history`, `external_api_usage`.

**Application.** `ReleaseRepository` trait; `ReleaseService` (range ≤ 366 days, summary); `ReleaseSyncService` with `enrich_movies`, `sync_comics`, `sync_for_character` (one OMDb call per film however many characters share it; `imdb_id` is unique), `discover`, `status`. Traits `MovieMetadataClient`, `MovieCatalog`, `ComicReleaseSource` keep OMDb and files out of the application crate.

**Infrastructure.** `OmdbClient` (key from `MARVEL_EXTERNAL__OMDB_API_KEY`, never logged; 10 s timeout; retries with backoff on network errors and 5xx only; `Invalid API key!` and `Request limit reached!` stop the run), `TomlMovieCatalog`, `FileComicSource`.

**Failsafes.** Sync never deletes (missing rows go `stale`); a comic window that returns zero rows where rows exist changes nothing; title mismatches go `needs_review`; date moves go to history and show as "Moved from"; daily OMDb budget; circuit breaker after 5 consecutive failures; a second concurrent sync of the same kind returns `already_running`; `MARVEL_RELEASES__ENABLED=false` makes the routes 404 and hides the nav link.

**API.** `GET /releases`, `/releases/summary`, `/releases/{id}`, `/characters/{id}/releases`; admin `POST /sync/releases/movies|comics`, `GET /sync/releases/discover`; `GET /sync/releases/status`. Character sync tags releases unless `skip_releases=true`.

**Frontend.** Route `/calendar?view&date&start&end&tab&variants&character` (all strings, bad values corrected with `replace`). Views: Day, 3 Days, Work Week, Week (columns), Month (grid with 3 chips and "+N more"), Year (heat map that drills into month). Comics/Movies tabs, variants toggle, character filter chip, detail modal, agenda list under 640 px, keys `t`, `v`, ←/→, `1`–`6`, `g l`. Character detail gets a **Releases** tab. Cache list and summary responses by range with stale-while-revalidate and prefetch the next range.

**CLI.** `marvel-cli releases list|sync-movies|sync-comics|sync-all|discover|status`; `--skip-releases` on `sync`, `search`, `sync-all`. Exit codes: 0 success, 2 partial, 1 failed.

