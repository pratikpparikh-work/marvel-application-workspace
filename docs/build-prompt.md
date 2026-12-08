# Build Prompt: Marvel Character Manager

> **Purpose**: This document is a complete, self-contained build prompt. Copy the entire content below into a new conversation (or feed it to an agent) to reconstruct the **Marvel Character Manager** — a three-layer (clean/hexagonal) Rust workspace from scratch. Every architectural decision, dependency, file path, and code pattern is specified here.

---

## 1. Project Overview

Build a **three-layer Marvel character management application** in pure Rust:

| Crate | Layer | Responsibility |
|---|---|---|
| `marvel-core` | Shared Kernel | Error types, shared types (`Id`, `Timestamp`, `Paginated`), constants |
| `marvel-domain` | Domain | Entities, value objects, enums (pure Rust, no infra deps) |
| `marvel-application` | Application | Services, DTOs, validation, repository/auth/cache/session traits |
| `marvel-infrastructure` | Infrastructure | PostgreSQL repos (sqlx), Moka/DashMap cache, Argon2, JWT, config loading |
| `marvel-api` | Presentation (Backend) | Salvo web server, handlers, middleware, routing, state wiring |
| `marvel-app` | Presentation (Frontend) | Dioxus SSR/desktop/web app with components, hooks, stores |

**Dependency direction**: `core` → `domain` → `application` → `infrastructure` → `api`

**Rules**:
- Infrastructure never imports application; application defines traits, infrastructure implements them
- Domain has no infrastructure dependencies (pure Rust)
- All cross-crate types must be defined in `core` or `domain`
- Use `rustfmt` default formatting
- No comments unless explicitly needed for complex logic
- Use `tracing` for logging (info, warn, error levels)
- Use `thiserror` for error types
- Use `async_trait` for trait async methods
- Prefer `anyhow` for application-level error handling in main binaries
- Use conventional commits

---

## 2. Workspace Setup

### 2.1 Root `Cargo.toml`

Create `/Cargo.toml` (workspace root):

```toml
[workspace]
resolver = "3"
members = [
    "crates/marvel-core",
    "crates/marvel-domain",
    "crates/marvel-application",
    "crates/marvel-infrastructure",
    "crates/marvel-api",
    "crates/marvel-app",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.95.0"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
# Core shared crates
thiserror = "2.0.21"
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.154"
uuid = { version = "1.29.0", features = ["v4", "v7", "serde", "js"] }
chrono = { version = "0.4.45", features = ["serde"] }
tracing = "0.1.44"
tracing-subscriber = { version = "0.3.23", features = ["env-filter", "json", "fmt"] }
tokio = { version = "1.54.1", features = ["full"] }
async-trait = "0.1.92"
dashmap = "6.2.1"
rand = "0.9.5"

# Web framework
salvo = { version = "1.2.2", features = ["full"] }
salvo-jwt-auth = "1.2.2"
salvo-session = "1.2.2"

# Database
sqlx = { version = "0.9.1", features = ["postgres", "runtime-tokio", "macros", "migrate", "chrono", "uuid", "json"] }

# Cache
moka = { version = "0.12.16", features = ["future"] }
redis = "0.32.5"

# Auth
argon2 = "0.6.0"
jsonwebtoken = { version = "12.0.0", features = ["aws_lc_rs"] }

# Config
config = "0.15.27"
dotenvy = "0.15.7"

# HTTP client
reqwest = { version = "0.13.5", features = ["json", "gzip", "brotli", "rustls"] }

# CLI
clap = { version = "4.6.7", features = ["derive", "env"] }

# Frontend
dioxus = { version = "0.7", features = ["logger", "hooks"] }
dioxus-desktop = "0.7"

# Misc
serde_path_to_error = "0.1.20"
tower-http = { version = "0.6.11", features = ["cors", "compression-br", "compression-gzip", "limit"] }

[profile.release]
lto = true
codegen-units = 1
panic = "abort"

[profile.release.package."*"]
opt-level = 3

[profile.dev]
opt-level = 1
```

### 2.2 `.cargo/config.toml`

```toml
[build]
```

### 2.3 `.env.example`

```env
# Marvel Character Application - Environment Configuration
# Copy this file to .env and fill in your values
# cp .env.example .env

# --- Server Configuration ---
MARVEL_SERVER__HOST=0.0.0.0
MARVEL_SERVER__PORT=8080
MARVEL_SERVER__WORKERS=4

# --- Database Configuration ---
MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel
MARVEL_DATABASE__POOL_SIZE=10
MARVEL_DATABASE__CONNECT_TIMEOUT=30

# --- Cache Configuration ---
MARVEL_CACHE__TYPE=moka
MARVEL_CACHE__TTL_SECONDS=300
MARVEL_CACHE__MAX_CAPACITY=10000
# If using Redis:
# MARVEL_CACHE__REDIS_URL=redis://localhost:6379

# --- Authentication Configuration ---
# Generate a secure secret: openssl rand -hex 32
MARVEL_AUTH__JWT_SECRET=change-this-to-a-secure-random-string-at-least-32-bytes
MARVEL_AUTH__JWT_EXPIRY_SECONDS=3600
MARVEL_AUTH__REFRESH_TOKEN_EXPIRY_SECONDS=604800
MARVEL_AUTH__ARGON2_MEMORY_COST=65536
MARVEL_AUTH__ARGON2_TIME_COST=3
MARVEL_AUTH__ARGON2_PARALLELISM=4

# --- Rate Limiting ---
MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE=60
MARVEL_RATE_LIMIT__BURST=10

# --- ACME / TLS (production only) ---
MARVEL_ACME__ENABLED=false
MARVEL_ACME__DOMAINS=api.marvel-app.example.com
MARVEL_ACME__CACHE_DIR=./acme-cache

# --- Logging ---
MARVEL_LOGGING__LEVEL=info
MARVEL_LOGGING__FORMAT=json
```

---

## 3. Crate: `marvel-core`

**Path**: `crates/marvel-core/`
**Dependencies**: `thiserror`, `serde`, `uuid`, `chrono`
**No dependencies on any other workspace crate.**

### 3.1 `Cargo.toml`

```toml
[package]
name = "marvel-core"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Shared kernel: error types, traits, constants for the Marvel character application"

[dependencies]
thiserror.workspace = true
serde.workspace = true
uuid.workspace = true
chrono.workspace = true

[lib]
name = "marvel_core"
path = "src/lib.rs"
```

### 3.2 `src/lib.rs`

```rust
pub mod constants;
pub mod error;
pub mod types;

pub use error::{AppError, AppResult, ErrorCategory, ErrorDetail};
pub use types::{Id, Paginated, Timestamp};
```

### 3.3 `src/constants.rs`

All constants used across the application:

```rust
pub const MAX_PAGE_SIZE: u64 = 100;
pub const DEFAULT_PAGE_SIZE: u64 = 20;
pub const MAX_PAGE_SIZE_I32: i32 = 100;
pub const DEFAULT_PAGE_SIZE_I32: i32 = 20;
pub const TOKEN_EXPIRY_SECONDS: u64 = 3600;
pub const REFRESH_TOKEN_EXPIRY_SECONDS: u64 = 604800;

pub const MAX_ALIAS_LENGTH: usize = 100;
pub const MAX_REAL_NAME_LENGTH: usize = 100;
pub const MAX_TEAM_NAME_LENGTH: usize = 100;
pub const MAX_POWER_NAME_LENGTH: usize = 100;
pub const MAX_ROSTER_NAME_LENGTH: usize = 100;

pub const MIN_PASSWORD_LENGTH: usize = 8;
pub const MAX_PASSWORD_LENGTH: usize = 128;

pub const ARGON2_MEMORY_COST: u32 = 65536;
pub const ARGON2_TIME_COST: u32 = 3;
pub const ARGON2_PARALLELISM: u32 = 4;

pub const CACHE_TTL_SECONDS: u64 = 300;
pub const CACHE_MAX_CAPACITY: u64 = 10000;

pub const API_VERSION: &str = "v1";
pub const API_BASE: &str = "/api/v1";

pub const DEFAULT_SERVER_HOST: &str = "0.0.0.0";
pub const DEFAULT_SERVER_PORT: u16 = 8080;
pub const DEFAULT_SERVER_WORKERS: usize = 4;

pub const DEFAULT_DATABASE_POOL_SIZE: u32 = 10;
pub const DEFAULT_DATABASE_CONNECT_TIMEOUT: u64 = 30;

pub const DEFAULT_RATE_LIMIT_PER_MINUTE: u64 = 60;
pub const DEFAULT_RATE_LIMIT_BURST: u64 = 10;

pub const DEFAULT_LOG_LEVEL: &str = "info";
pub const DEFAULT_LOG_FORMAT: &str = "json";

pub const JWT_ALGORITHM: &str = "HS256";
pub const JWT_ISSUER: &str = "marvel-app";

pub const ERROR_CODE_BAD_REQUEST: &str = "BAD_REQUEST";
pub const ERROR_CODE_NOT_FOUND: &str = "NOT_FOUND";
pub const ERROR_CODE_VALIDATION: &str = "VALIDATION_ERROR";
pub const ERROR_CODE_UNAUTHORIZED: &str = "UNAUTHORIZED";
pub const ERROR_CODE_FORBIDDEN: &str = "FORBIDDEN";
pub const ERROR_CODE_CONFLICT: &str = "CONFLICT";
pub const ERROR_CODE_RATE_LIMITED: &str = "RATE_LIMITED";
pub const ERROR_CODE_INTERNAL: &str = "INTERNAL_ERROR";
```

Include unit tests for each constant group.

### 3.4 `src/types.rs`

```rust
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Id(pub Uuid);

impl Id {
    pub fn new() -> Self { Self(Uuid::new_v4()) }
    pub fn from_uuid(uuid: Uuid) -> Self { Self(uuid) }
    pub fn nil() -> Self { Self(Uuid::nil()) }
    pub fn as_uuid(&self) -> Uuid { self.0 }
    pub fn as_str(&self) -> String { self.0.as_simple().to_string() }
}

impl Default for Id { fn default() -> Self { Self::new() } }
impl From<Uuid> for Id { fn from(uuid: Uuid) -> Self { Self(uuid) } }
impl From<Id> for Uuid { fn from(id: Id) -> Self { id.0 } }
impl FromStr for Id {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> { Uuid::parse_str(s).map(Self) }
}
impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timestamp {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Timestamp {
    pub fn now() -> Self {
        let now = Utc::now();
        Self { created_at: now, updated_at: now }
    }
    pub fn touch(&mut self) { self.updated_at = Utc::now(); }
}

impl Default for Timestamp { fn default() -> Self { Self::now() } }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub page: u64,
    pub limit: u64,
    pub total: u64,
}

impl<T> Paginated<T> {
    pub fn new(data: Vec<T>, page: u64, limit: u64, total: u64) -> Self {
        Self { data, page, limit, total }
    }
    pub fn total_pages(&self) -> u64 {
        if self.limit == 0 { return 0; }
        self.total.div_ceil(self.limit)
    }
    pub fn has_next(&self) -> bool { self.page < self.total_pages() }
    pub fn has_prev(&self) -> bool { self.page > 1 }
    pub fn map<U, F: Fn(T) -> U>(self, f: F) -> Paginated<U> {
        Paginated { data: self.data.into_iter().map(f).collect(), page: self.page, limit: self.limit, total: self.total }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer { Presentation, Application, Data }

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Presentation => write!(f, "presentation"),
            Self::Application => write!(f, "application"),
            Self::Data => write!(f, "data"),
        }
    }
}
```

Include comprehensive unit tests for all types.

### 3.5 `src/error.rs`

The `AppError` enum with `ErrorCategory`, `ErrorDetail`, and `AppResult<T>`:

```rust
use std::fmt;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    NotFound, ValidationError, Unauthorized, Forbidden, Conflict, RateLimited, Internal,
}

impl fmt::Display for ErrorCategory { /* NOT_FOUND, VALIDATION_ERROR, etc. */ }
impl ErrorCategory { pub fn status_code(&self) -> u16 { /* 404, 400, 401, 403, 409, 429, 500 */ } }

#[derive(Debug, Error)]
pub enum AppError {
    Category { category: ErrorCategory, message: String, details: Vec<ErrorDetail> },
    NotFound(String),
    Validation(String),
    ValidationDetailed { message: String, details: Vec<ErrorDetail> },
    Unauthorized(String),
    Forbidden(String),
    Conflict(String),
    RateLimited(String),
    Internal(String),
    Database(String),
    Cache(String),
    Auth(String),
    Serialization(String),
    External(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDetail { pub field: String, pub message: String }

impl AppError {
    pub fn category(&self) -> ErrorCategory { /* maps each variant */ }
    pub fn status_code(&self) -> u16 { self.category().status_code() }
    pub fn details(&self) -> Vec<ErrorDetail> { /* Category and ValidationDetailed return details */ }
    // Constructor methods: not_found, validation, validation_detailed, unauthorized,
    // forbidden, conflict, rate_limited, internal, database, cache, auth, serialization, external
}

pub type AppResult<T> = Result<T, AppError>;
```

Include unit tests for all error variants and constructors.

---

## 4. Crate: `marvel-domain`

**Path**: `crates/marvel-domain/`
**Dependencies**: `marvel-core`, `serde`, `uuid`, `chrono`
**No infrastructure dependencies.**

### 4.1 `Cargo.toml`

```toml
[package]
name = "marvel-domain"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Domain layer: entities, value objects, enums for the Marvel character application"

[dependencies]
marvel-core = { path = "../marvel-core" }
serde.workspace = true
uuid.workspace = true
chrono.workspace = true

[dev-dependencies]
serde_json.workspace = true

[lib]
name = "marvel_domain"
path = "src/lib.rs"
```

### 4.2 `src/lib.rs`

```rust
pub mod enums;
pub mod models;
pub mod value_objects;

pub use enums::{Alignment, MediaType, PowerCategory, Role, Status};
pub use models::{Appearance, Character, CustomRoster, Favorite, Power, RosterCharacter, Team, User};
pub use value_objects::{Alias, Email, RealName};
```

### 4.3 `src/enums/mod.rs`

```rust
pub mod alignment;
pub mod media_type;
pub mod power_category;
pub mod role;
pub mod status;

pub use alignment::Alignment;
pub use media_type::MediaType;
pub use power_category::PowerCategory;
pub use role::Role;
pub use status::Status;
```

### 4.4 Enums (each in its own file)

Each enum follows the same pattern: `Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default` derives, `#[serde(rename_all = "lowercase")]`, `as_str()`, `Display`, `FromStr`, and unit tests.

**`src/enums/role.rs`**: `Admin` (default), `Moderator`, `User` — with `is_admin()`, `is_moderator_or_above()`

**`src/enums/alignment.rs`**: `Hero` (default), `Villain`, `AntiHero`

**`src/enums/status.rs`**: `Active` (default), `Retired`, `Deceased`

**`src/enums/media_type.rs`**: `Comic` (default), `Film`, `Tv`, `Game`

**`src/enums/power_category.rs`**: `Physical` (default), `Energy`, `Mental`, `Cosmic`, `Tech`

### 4.5 `src/value_objects/mod.rs`

```rust
pub mod alias;
pub mod email;
pub mod real_name;

pub use alias::Alias;
pub use email::Email;
pub use real_name::RealName;
```

### 4.6 Value Objects (each in its own file)

Each value object is a newtype struct wrapping `String`, with `new()` returning `Result<Self, String>`, `as_str()`, `Deref`, `Display`, `AsRef<str>`, `TryFrom<String>`, `TryFrom<&str>`, and unit tests.

**`src/value_objects/alias.rs`**: Trims whitespace, validates non-empty and max length (`MAX_ALIAS_LENGTH` from core constants).

**`src/value_objects/real_name.rs`**: Same pattern, uses `MAX_REAL_NAME_LENGTH`.

**`src/value_objects/email.rs`**: Trims, lowercases, validates format (must contain `@`, local part non-empty, domain contains `.`, no double dots, no leading/trailing dots in local part, max 254 chars, local part max 64 chars).

### 4.7 `src/models/mod.rs`

```rust
pub mod appearance;
pub mod character;
pub mod favorite;
pub mod power;
pub mod roster;
pub mod team;
pub mod user;

pub use appearance::Appearance;
pub use character::Character;
pub use favorite::Favorite;
pub use power::Power;
pub use roster::{CustomRoster, RosterCharacter};
pub use team::Team;
pub use user::User;
```

### 4.8 Domain Models

Each model is a struct with `id: Id`, domain-specific fields, `timestamps: Timestamp` (or `created_at`), and methods `new()`, `with_id()`, and domain-specific mutators that call `timestamps.touch()`.

**`src/models/character.rs`**: Fields: `id, alias: Alias, real_name: RealName, description: Option<String>, alignment: Alignment, status: Status, affiliation_id: Option<Id>, timestamps: Timestamp`. Methods: `new()`, `with_id()`, `update_affiliation()`, `update_status()`, `update_alignment()`, `add_description()`.

**`src/models/user.rs`**: Fields: `id, email: Email, password_hash: String, role: Role, timestamps: Timestamp`. Methods: `new()`, `with_id()`, `update_email()`, `update_role()`, `update_password_hash()`, `is_admin()`, `is_moderator_or_above()`.

**`src/models/team.rs`**: Fields: `id, name: String, description: Option<String>, timestamps: Timestamp`. Methods: `new()`, `with_id()`, `update_name()`, `update_description()`.

**`src/models/power.rs`**: Fields: `id, name: String, description: Option<String>, category: PowerCategory, timestamps: Timestamp`. Methods: `new()`, `with_id()`, `update_name()`, `update_description()`, `update_category()`.

**`src/models/appearance.rs`**: Fields: `id, character_id: Id, title: String, media_type: MediaType, release_date: Option<NaiveDate>, created_at: Timestamp`. Methods: `new()`, `with_id()`, `update_title()`, `update_media_type()`, `update_release_date()`.

**`src/models/favorite.rs`**: Fields: `user_id: Id, character_id: Id, created_at: Timestamp`. Methods: `new()`, `with_created_at()`.

**`src/models/roster.rs`**: Two structs:
- `CustomRoster`: Fields: `id, user_id: Id, name: String, timestamps: Timestamp`. Methods: `new()`, `with_id()`, `update_name()`, `add_character() -> RosterCharacter`.
- `RosterCharacter`: Fields: `roster_id: Id, character_id: Id`. Methods: `new()`.

All models derive `Debug, Clone, Serialize, Deserialize` and have inline `#[cfg(test)]` modules.

---

## 5. Crate: `marvel-application`

**Path**: `crates/marvel-application/`
**Dependencies**: `marvel-core`, `marvel-domain`, `serde`, `serde_json`, `uuid`, `chrono`, `thiserror`, `tracing`, `async-trait`

### 5.1 `Cargo.toml`

```toml
[package]
name = "marvel-application"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Application layer: services, DTOs, validation, and repository trait definitions"

[dependencies]
marvel-core = { path = "../marvel-core" }
marvel-domain = { path = "../marvel-domain" }
serde.workspace = true
serde_json.workspace = true
uuid.workspace = true
chrono.workspace = true
thiserror.workspace = true
tracing.workspace = true
async-trait.workspace = true

[lib]
name = "marvel_application"
path = "src/lib.rs"
```

### 5.2 `src/lib.rs`

```rust
pub mod dtos;
pub mod queries;
pub mod services;
pub mod traits;
pub mod validation;

pub use dtos::*;
pub use queries::*;
pub use services::{
    AppearanceService, AuthService, CharacterService, FavoriteService, PowerService, RosterService,
    TeamService,
};
pub use traits::*;
```

### 5.3 `src/traits/mod.rs`

```rust
pub mod auth;
pub mod cache;
pub mod repository;
pub mod session;

pub use auth::{PasswordHasher, TokenClaims, TokenService};
pub use cache::Cache;
pub use repository::{
    AppearanceRepository, CharacterRepository, FavoriteRepository, PowerRepository,
    RepositoryError, RosterRepository, TeamRepository, UserRepository,
};
pub use session::SessionStore;
```

### 5.4 Traits

**`src/traits/auth.rs`**:
- `PasswordHasher` (async trait): `hash(&self, password: &str) -> AppResult<String>`, `verify(&self, password: &str, hash: &str) -> AppResult<bool>`
- `TokenClaims` (struct): `sub, email, role, token_type, exp, iat`
- `TokenService` (async trait): `generate_access_token()`, `generate_refresh_token()`, `validate_access_token()`, `validate_refresh_token()`, `revoke_token()`

**`src/traits/cache.rs`**:
- `Cache` (async trait): `get<T>()`, `set<T>()`, `evict()`, `clear_pattern()`, `clear_all()` — uses `serde::Serialize`/`DeserializeOwned`, `Duration`

**`src/traits/session.rs`**:
- `SessionStore` (async trait): `store_session()`, `get_session()`, `invalidate_session()`, `invalidate_all_user_sessions()`

**`src/traits/repository.rs`**:
- `RepositoryError` enum: `NotFound(String)`, `Conflict(String)`, `Database(String)`, `Serialization(String)`
- `CharacterRepository` (async trait): `find_by_id`, `find_all`, `search`, `find_by_team`, `find_by_power`, `save`, `delete`, `count_powers`, `count_appearances`, `find_powers_for_character`, `find_summaries`, `find_team_summary`, `assign_power`, `unassign_power`, `replace_powers`
- `TeamRepository` (async trait): `find_by_id`, `find_all`, `find_by_name`, `save`, `delete`, `count_characters`, `find_characters`
- `PowerRepository` (async trait): `find_by_id`, `find_all`, `find_by_category`, `save`, `delete`, `count_characters`, `assign_to_character`, `unassign_from_character`, `find_by_character`
- `AppearanceRepository` (async trait): `find_by_id`, `find_by_character`, `save`, `delete`
- `UserRepository` (async trait): `find_by_id`, `find_by_email`, `save`, `delete`
- `FavoriteRepository` (async trait): `find_by_user`, `find_by_user_and_character`, `save`, `delete`, `delete_by_user`
- `RosterRepository` (async trait): `find_by_id`, `find_by_user`, `save`, `delete`, `add_character`, `remove_character`, `find_characters`, `find_roster_characters`

### 5.5 `src/dtos/mod.rs`

All DTOs derive `Debug, Clone, Serialize, Deserialize`. Include `From` impls for domain-to-DTO conversions.

Request DTOs: `CreateCharacterRequest`, `UpdateCharacterRequest`, `CreateTeamRequest`, `UpdateTeamRequest`, `CreatePowerRequest`, `UpdatePowerRequest`, `CreateAppearanceRequest`, `UpdateAppearanceRequest`, `RegisterRequest`, `LoginRequest`, `RefreshRequest`, `CreateFavoriteRequest`, `CreateRosterRequest`, `UpdateRosterRequest`, `AddRosterCharacterRequest`

Response DTOs: `CharacterResponse`, `CharacterSummary`, `TeamSummary`, `TeamResponse`, `PowerSummary`, `PowerResponse`, `AppearanceResponse`, `UserSummary`, `LoginResponse`, `RefreshResponse`, `RegisterResponse`, `FavoriteResponse`, `RosterResponse`, `RosterCharacterResponse`, `DeleteResponse`, `BooleanResponse`

Include a `prelude` module re-exporting all DTOs.

### 5.6 `src/queries/mod.rs` and `src/queries/character_query.rs`

Query structs for filtering/searching: `CharacterQuery`, `CharacterFilter`, `TeamQuery`, `PowerQuery`, `AppearanceQuery`, `RosterQuery`.

### 5.7 `src/validation.rs`

Validation functions: `validate_string_field`, `validate_password`, `validate_alias`, `validate_real_name`, `validate_team_name`, `validate_power_name`, `validate_roster_name`, `validate_email`, `validate_pagination`, `validate_ttl`.

Password validation: min 8 chars, max 128 chars, must contain uppercase, lowercase, and digit.

### 5.8 `src/services/`

Each service is a `#[derive(Clone)]` struct wrapping `Arc<dyn SomeRepository>` (and sometimes multiple repos). Pattern:

```rust
#[derive(Clone)]
pub struct CharacterService {
    repo: Arc<dyn CharacterRepository>,
}

impl CharacterService {
    pub fn new(repo: Arc<dyn CharacterRepository>) -> Self { Self { repo } }
    
    pub async fn get_by_id(&self, id: &Id) -> AppResult<CharacterResponse> {
        // find_by_id, map errors to AppError::database, return AppError::not_found if None
        // Then enrich with powers, appearances_count, affiliation summary
    }
    
    pub async fn list(&self, page: u64, limit: u64, filter: &CharacterFilter) -> AppResult<Paginated<CharacterResponse>> {
        // validate_pagination, build CharacterQuery, search, enrich each result
    }
    
    pub async fn create(&self, req: &CreateCharacterRequest) -> AppResult<CharacterResponse> {
        // validate input, construct domain entity, save, assign powers, return get_by_id
    }
    
    pub async fn update(&self, id: &Id, req: &UpdateCharacterRequest) -> AppResult<CharacterResponse> {
        // validate, find existing, update fields, save, replace_powers, return get_by_id
    }
    
    pub async fn delete(&self, id: &Id) -> AppResult<()> {
        // delete from repo
    }
}
```

Services to create:
- `auth_service.rs`: `AuthService` — wraps `UserRepository`, `PasswordHasher`, `TokenService`. Methods: `register()`, `login()`, `refresh()`, `verify_token()`, `logout()`
- `character_service.rs`: `CharacterService` — wraps `CharacterRepository`. Methods: `get_by_id()`, `list()`, `create()`, `update()`, `delete()`
- `team_service.rs`: `TeamService` — wraps `TeamRepository`. Methods: `get_by_id()`, `list()`, `create()`, `update()`, `delete()`
- `power_service.rs`: `PowerService` — wraps `PowerRepository`. Methods: `get_by_id()`, `list()`, `create()`, `update()`, `delete()`, `find_by_character()`
- `appearance_service.rs`: `AppearanceService` — wraps `AppearanceRepository`. Methods: `get_by_id()`, `list_by_character()`, `create()`, `update()`, `delete()`
- `favorite_service.rs`: `FavoriteService` — wraps `FavoriteRepository` + `CharacterRepository`. Methods: `list_by_user()`, `add()`, `remove()`, `is_favorite()`
- `roster_service.rs`: `RosterService` — wraps `RosterRepository` + `CharacterRepository`. Methods: `get_by_id()`, `list_by_user()`, `create()`, `update()`, `delete()`, `add_character()`, `remove_character()`

### 5.9 `src/services/mod.rs`

```rust
pub mod appearance_service;
pub mod auth_service;
pub mod character_service;
pub mod favorite_service;
pub mod power_service;
pub mod roster_service;
pub mod team_service;

pub use appearance_service::AppearanceService;
pub use auth_service::AuthService;
pub use character_service::CharacterService;
pub use favorite_service::FavoriteService;
pub use power_service::PowerService;
pub use roster_service::RosterService;
pub use team_service::TeamService;
```

---

## 6. Crate: `marvel-infrastructure`

**Path**: `crates/marvel-infrastructure/`
**Dependencies**: `marvel-core`, `marvel-domain`, `marvel-application`, `sqlx`, `moka`, `redis` (optional), `argon2`, `jsonwebtoken`, `uuid`, `chrono`, `tracing`, `config`, `dotenvy`, `tokio`, `async-trait`, `dashmap`, `serde_json`, `rand`, `serde`

### 6.1 `Cargo.toml`

```toml
[package]
name = "marvel-infrastructure"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Data layer: PostgreSQL repositories, Moka cache, Argon2 hashing, JWT service"

[dependencies]
marvel-core = { path = "../marvel-core" }
marvel-domain = { path = "../marvel-domain" }
marvel-application = { path = "../marvel-application" }
sqlx.workspace = true
moka.workspace = true
redis = { workspace = true, optional = true }
argon2.workspace = true
jsonwebtoken.workspace = true
uuid.workspace = true
chrono.workspace = true
tracing.workspace = true
config.workspace = true
dotenvy.workspace = true
tokio.workspace = true
async-trait.workspace = true
dashmap.workspace = true
serde_json.workspace = true
rand.workspace = true
serde = { workspace = true }

[features]
default = ["moka-cache"]
moka-cache = []
redis-cache = ["dep:redis"]
offline = ["dashmap-cache"]
dashmap-cache = []

[lib]
name = "marvel_infrastructure"
path = "src/lib.rs"
```

### 6.2 `src/lib.rs`

```rust
pub mod auth;
pub mod cache;
pub mod config;
pub mod persistence;

pub use auth::{Argon2Hasher, JwtService};
pub use cache::{Cache, DashMapCache, MokaCache};
pub use config::AppConfig;
pub use persistence::postgres::{
    PostgresAppearanceRepository, PostgresCharacterRepository, PostgresFavoriteRepository,
    PostgresPowerRepository, PostgresRosterRepository, PostgresTeamRepository,
    PostgresUserRepository,
};
pub use persistence::Database;
```

### 6.3 `src/config/mod.rs`

```rust
pub mod settings;
pub use settings::AppConfig;
```

### 6.4 `src/config/settings.rs`

`AppConfig` with nested config structs: `ServerConfig`, `DatabaseConfig`, `CacheConfig`, `AuthConfig`, `RateLimitConfig`, `AcmeConfig`, `LoggingConfig`. All have `Default` implementations. `AppConfig::load(env, config_dir)` uses the `config` crate to merge TOML files + environment variables with `MARVEL` prefix and `__` separator. `AppConfig::from_env()` loads `.env` via `dotenvy`, reads `MARVEL_ENV` and `MARVEL_CONFIG_DIR`, overrides `DATABASE_URL` and `JWT_SECRET` env vars.

### 6.5 `src/auth/mod.rs`

```rust
pub mod argon2_hasher;
pub mod jwt_service;

pub use argon2_hasher::Argon2Hasher;
pub use jwt_service::JwtService;
```

### 6.6 `src/auth/argon2_hasher.rs`

`Argon2Hasher` struct wrapping `argon2::Argon2<'static>`. Constructor: `new(memory_cost, time_cost, parallelism)`. `Default` impl uses core constants. Implements `PasswordHasher` trait from application layer. Uses `rand::rng().fill_bytes()` for salt generation.

### 6.7 `src/auth/jwt_service.rs`

`JwtService` struct with `EncodingKey`, `DecodingKey`, `Algorithm::HS256`, `access_token_expiry`, `refresh_token_expiry`. Internal `Claims` struct with `sub, email, role, exp, iat, typ`. Implements `TokenService` trait. Validates token type ("access" vs "refresh"). Returns `AppError::unauthorized` for expired/invalid tokens.

### 6.8 `src/cache/mod.rs`

```rust
pub mod dashmap_cache;
pub mod moka_cache;

pub use dashmap_cache::DashMapCache;
pub use moka_cache::MokaCache;
pub use marvel_application::Cache;
```

### 6.9 `src/cache/moka_cache.rs`

`MokaCache` wrapping `moka::future::Cache<String, String>`. Implements `Cache` trait. `new(max_capacity, ttl)`, `with_default_ttl(max_capacity)`. Serializes values to JSON strings. Pattern-based clearing via iteration.

### 6.10 `src/cache/dashmap_cache.rs`

`DashMapCache` wrapping `Arc<DashMap<String, (String, Instant)>>`. Implements `Cache` trait with 300-second TTL. Used for offline mode.

### 6.11 `src/persistence/mod.rs`

```rust
pub mod migration;
pub mod postgres;

pub use postgres::Database;
pub use postgres::{
    PostgresAppearanceRepository, PostgresCharacterRepository, PostgresFavoriteRepository,
    PostgresPowerRepository, PostgresRosterRepository, PostgresTeamRepository,
    PostgresUserRepository,
};
```

### 6.12 `src/persistence/postgres/mod.rs`

`Database` struct wrapping `sqlx::PgPool`. Constructor: `new(database_url, pool_size, connect_timeout)`. Methods: `pool()`, `health_check()`, `close()`.

Each repository follows the same pattern:
- Struct wrapping `Arc<Database>`
- `new(pool: Arc<Database>)` constructor
- `row_to_*` helper function for mapping `PgRow` → domain entity
- `#[async_trait]` impl of the corresponding repository trait
- Uses `sqlx::query` with raw SQL, `.bind()`, `.fetch_optional()`, `.fetch_all()`, `.fetch_one()`, `.fetch_scalar()`
- `ON CONFLICT (id) DO UPDATE` for upserts
- Error mapping: `RepositoryError::Database(e.to_string())`

Repository files:
- `character_repo.rs` — includes dynamic SQL building for filtered search with `search_with_filters()` and `count_with_filters()` helper methods
- `team_repo.rs`
- `power_repo.rs`
- `appearance_repo.rs`
- `user_repo.rs`
- `favorite_repo.rs` — upserts with `ON CONFLICT DO NOTHING` and fallback SELECT
- `roster_repo.rs`

### 6.13 `src/persistence/migration.rs`

`Migrator` struct wrapping `Pool<Postgres>`. Methods: `new(database_url)`, `run_migrations(migrations_dir)`, `run_migrations_from_path(path)`, `current_version()`.

---

## 7. Crate: `marvel-api`

**Path**: `crates/marvel-api/`
**Dependencies**: All workspace crates, `salvo`, `salvo-jwt-auth`, `salvo-session`, `tokio`, `tracing`, `tracing-subscriber`, `serde`, `serde_json`, `serde_path_to_error`, `config`, `dotenvy`, `clap`, `uuid`, `chrono`, `tower-http`, `async-trait`

### 7.1 `Cargo.toml`

```toml
[package]
name = "marvel-api"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Presentation layer (backend): Salvo web server with JWT auth, handlers, and middleware"

[dependencies]
marvel-core = { path = "../marvel-core" }
marvel-domain = { path = "../marvel-domain" }
marvel-application = { path = "../marvel-application" }
marvel-infrastructure = { path = "../marvel-infrastructure" }
salvo.workspace = true
salvo-jwt-auth.workspace = true
salvo-session.workspace = true
tokio.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
serde.workspace = true
serde_json.workspace = true
serde_path_to_error.workspace = true
config.workspace = true
dotenvy.workspace = true
clap.workspace = true
uuid.workspace = true
chrono.workspace = true
tower-http.workspace = true
async-trait.workspace = true

[lib]
name = "marvel_api"
path = "src/lib.rs"

[[bin]]
name = "marvel-api"
path = "src/main.rs"
```

### 7.2 `src/lib.rs`

```rust
pub mod app;
pub mod extractors;
pub mod handlers;
pub mod middleware;
pub mod state;
pub mod state_handler;

pub use app::create_router;
pub use state::AppState;
```

### 7.3 `src/main.rs`

CLI entry point using `clap::Parser`. Loads `AppConfig::from_env()`, initializes tracing, creates `Database`, runs health check, builds `AppState`, creates router, binds TCP listener, serves.

CLI args: `--host`, `--port`, `--env`, `--config-dir`, `--migrations-dir`.

### 7.4 `src/state.rs`

`AppState` struct holding all services and infrastructure:
- `config: AppConfig`
- `database: Arc<Database>`
- `cache: Arc<MokaCache>`
- `auth_service: AuthService`
- `character_service: CharacterService`
- `team_service: TeamService`
- `power_service: PowerService`
- `appearance_service: AppearanceService`
- `favorite_service: FavoriteService`
- `roster_service: RosterService`

`build_state(config, database)` function that wires everything together: creates repos, cache, hasher, token service, and all services.

### 7.5 `src/state_handler.rs`

`StateHandler` — Salvo handler that inserts `Arc<AppState>` into the depot via `depot.insert_typed()`.

### 7.6 `src/app.rs`

`create_router(state: Arc<AppState>) -> Router` — builds the full Salvo router:

**Middleware stack** (applied at root):
- `LoggingMiddleware::layer()` — Salvo `Logger`
- `StateHandler::new(state)` — injects AppState into depot
- `RateLimitMiddleware::new(requests_per_minute, burst)` — per-IP rate limiting
- CORS handler — allows all origins, GET/POST/PUT/DELETE/OPTIONS methods, `Content-Type` and `Authorization` headers

**Routes** (all under `api/v1`):
- `GET /health` — health check
- `POST /auth/register` — register new user
- `POST /auth/login` — login
- `POST /auth/refresh` — refresh access token
- `POST /auth/logout` — logout (requires Bearer token)
- `GET /characters` — list with pagination + filters (team_id, power_id, alignment, media_type, search)
- `GET /characters/{id}` — get character by ID
- `PUT /characters/{id}` — update character
- `DELETE /characters/{id}` — delete character
- `GET /characters/{id}/powers` — get character's powers
- `GET /teams` — list teams with pagination + search
- `POST /teams` — create team
- `GET /teams/{id}` — get team
- `PUT /teams/{id}` — update team
- `DELETE /teams/{id}` — delete team
- `GET /powers` — list powers with pagination + category filter
- `POST /powers` — create power
- `GET /powers/{id}` — get power
- `PUT /powers/{id}` — update power
- `DELETE /powers/{id}` — delete power
- `GET /appearances/{id}` — get appearance
- `PUT /appearances/{id}` — update appearance
- `DELETE /appearances/{id}` — delete appearance
- `GET /characters/{character_id}/appearances` — list appearances by character
- `POST /characters/{character_id}/appearances` — create appearance
- `GET /favorites` — list user favorites
- `POST /favorites/{character_id}` — add favorite
- `DELETE /favorites/{character_id}` — remove favorite
- `GET /rosters` — list user rosters
- `POST /rosters` — create roster
- `GET /rosters/{id}` — get roster
- `PUT /rosters/{id}` — update roster
- `DELETE /rosters/{id}` — delete roster
- `POST /rosters/{id}/characters` — add character to roster
- `DELETE /rosters/{id}/characters/{character_id}` — remove character from roster

All routes except `health`, `auth/*`, and `GET /characters` require `AuthMiddleware`.

### 7.7 `src/middleware/mod.rs`

```rust
pub mod auth;
pub mod logging;
pub mod rate_limit;
pub mod session;

pub use auth::AuthMiddleware;
pub use logging::LoggingMiddleware;
pub use rate_limit::RateLimitMiddleware;
pub use session::SessionMiddleware;
```

### 7.8 `src/middleware/auth.rs`

`AuthMiddleware` — Salvo handler that extracts Bearer token from `Authorization` header, calls `auth_service.verify_token()`, stores `user_id`, `user_email`, `user_role` in depot, or returns 401.

### 7.9 `src/middleware/logging.rs`

`LoggingMiddleware` — `init_tracing(log_level, log_format)` sets up `tracing_subscriber` with env filter and JSON or pretty format. `layer()` returns Salvo `Logger`.

### 7.10 `src/middleware/rate_limit.rs`

`RateLimitMiddleware` — in-memory per-IP rate limiting using `Mutex<HashMap<String, ClientState>>`. Tracks request count per 60-second window. Returns 429 if exceeded.

### 7.11 `src/middleware/session.rs`

`SessionMiddleware` — placeholder middleware that just passes through (calls `ctrl.call_next`).

### 7.12 `src/handlers/mod.rs`

```rust
pub mod appearance_handler;
pub mod auth_handler;
pub mod character_handler;
pub mod error;
pub mod favorite_handler;
pub mod health;
pub mod power_handler;
pub mod roster_handler;
pub mod team_handler;
```

### 7.13 `src/handlers/error.rs`

`ErrorResponse` with `ErrorBody` (code, message, details) and `ErrorDetail` (field, message). `app_error_to_response()` maps `AppError` to `(StatusCode, Json<ErrorResponse>)` using `err.status_code()` and `err.category().to_string()`.

### 7.14 Handlers pattern

Each handler follows the same pattern:
1. Extract `Arc<AppState>` from depot (or return 500 if missing)
2. Parse request body/JSON params
3. Call the appropriate service method
4. On success: render `Json(response)` with appropriate status code
5. On error: call `render_error(&e)` to get status + body, set status code, render

Handlers: `auth_handler.rs` (register, login, refresh, logout), `character_handler.rs` (list, get, update, delete, get_powers), `team_handler.rs` (list, get, create, update, delete), `power_handler.rs` (list, get, create, update, delete), `appearance_handler.rs` (list_by_character, get, create, update, delete), `favorite_handler.rs` (list, add, remove), `roster_handler.rs` (list, get, create, update, delete, add_character, remove_character), `health.rs` (health check).

### 7.15 `src/extractors/mod.rs`

```rust
pub mod auth_user;
pub mod pagination;

pub use auth_user::AuthUser;
pub use pagination::PaginationParams;
```

### 7.16 `src/extractors/auth_user.rs`

`AuthUser` struct with `id: Id, email: String, role: String`. `from_depot()` extracts from depot. `is_admin()`, `is_moderator_or_above()`.

### 7.17 `src/extractors/pagination.rs`

`PaginationParams` with `page: Option<u64>, limit: Option<u64>` and `page()`/`limit()` methods with defaults (1, 20) and clamping (max 100).

---

## 8. Crate: `marvel-app` (Frontend)

**Path**: `crates/marvel-app/`
**Dependencies**: `dioxus` 0.7 (with `router`, `asset` features), `dioxus-desktop` (optional), `manganis` 0.7, `serde`, `serde_json`, `tracing`, `reqwest` (conditional on target), `web-sys` (wasm32 only)

### 8.1 `Cargo.toml`

```toml
[package]
name = "marvel-app"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
description = "Presentation layer (frontend): Dioxus application for web SSR and desktop targets"

[dependencies]
dioxus = { workspace = true, features = ["router", "asset"] }
dioxus-desktop = { workspace = true, optional = true }
manganis = "0.7"
serde.workspace = true
serde_json.workspace = true
tracing.workspace = true

[target.'cfg(target_arch = "wasm32")'.dependencies]
reqwest = { version = "0.13", default-features = false, features = ["json"] }
web-sys = { version = "0.3", features = ["Window", "Storage"] }

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
reqwest.workspace = true

[features]
default = ["web"]
web = ["dioxus/fullstack"]
desktop = ["dioxus/desktop", "dioxus-desktop"]
ssr = ["dioxus/fullstack"]

[lib]
name = "marvel_app"
path = "src/lib.rs"

[[bin]]
name = "marvel-app"
path = "src/main.rs"
```

### 8.2 `src/lib.rs`

```rust
pub mod api;
pub mod app;
pub mod components;
pub mod hooks;
pub mod routes;
pub mod stores;

pub use app::{App, Route};
```

### 8.3 `src/main.rs`

```rust
use marvel_app::App;

fn main() {
    #[cfg(feature = "desktop")]
    { dioxus::LaunchBuilder::new().launch(App); }
    #[cfg(not(feature = "desktop"))]
    { dioxus::launch(App); }
}
```

### 8.4 `src/app.rs`

Dioxus router with `Route` enum: `HomePage`, `Login`, `Register`, `CharacterList`, `CharacterDetail { id: String }`, `TeamList`, `PowerList`, `FavoriteList`, `RosterList`, `RosterDetail { id: String }`. 

The `App` component uses `dioxus_router::router()` to check the current route via `router.current::<Route>()`. `Header` and `Footer` are conditionally rendered — they only appear when the route is **not** `Login` or `Register`. This ensures auth pages have no top navigation.

The `App` component also includes a `document::Link` for the CSS stylesheet. The no-flash-on-load theme application is handled in `UIStoreProvider`'s `use_signal` initializer (see Section 8.9).

**Startup redirect behavior**: When the app launches at `/` (HomePage), it checks auth status:
- If authenticated → redirects to `/characters`
- If not authenticated → redirects to `/login`

**Login/Register redirect behavior**: If a user is already authenticated and navigates to `/login` or `/register`, they are redirected to `/characters`.

After successful login, the user lands on the Characters page.

### 8.5 `src/routes.rs`

Route path constants: `ROUTE_CHARACTERS`, `ROUTE_TEAMS`, `ROUTE_POWERS`, `ROUTE_FAVORITES`, `ROUTE_ROSTERS`, `ROUTE_LOGIN`, `ROUTE_REGISTER`, `ROUTE_HOME`.

### 8.6 `src/api/mod.rs`

```rust
pub mod client;
pub mod types;

pub use client::ApiClient;
pub use types::*;
```

### 8.7 `src/api/client.rs`

`ApiClient` wrapping `reqwest::Client`, `base_url: String`, `token: Option<String>`. Methods for all CRUD operations on all entities. Uses bearer auth. Error handling parses `ErrorResponse` from API.

### 8.8 `src/api/types.rs`

Frontend-specific DTOs using `String` for IDs and dates (not `Id`/`DateTime`). Mirrors the backend DTOs but with string-based fields for JSON compatibility.

### 8.9 `src/stores/`

- `auth_store.rs`: `AuthStore` (token, user), `User` struct, `AuthContext`, `AuthStoreProvider` component. Token persistence to `localStorage` (wasm32 only).
- `ui_store.rs`: **`ThemeMode` enum** (`Dark`, `Light`, `System` with `System` as default). Provides `as_str()`, `resolve()` (returns `"light"` or `"dark"` based on mode and system preference via `window.matchMedia`), `apply()` (uses `document::eval` to set `data-theme` attribute on `<html>`), `save()`/`load()` (persistence to `localStorage` on wasm32). `UIStore` struct with `sidebar_open: bool` and `theme: ThemeMode`. `UIStoreProvider` component:
  - `use_signal` initializer calls `ThemeMode::load()` then `theme.apply()` for no-flash-on-load
  - `use_effect` reads theme from signal and calls `theme.save()` + `theme.apply()` whenever theme changes
  - Second `use_effect` sets up a `matchMedia('(prefers-color-scheme: dark)')` `change` event listener that updates `data-theme` when system preference changes (only active in `ThemeMode::System`)
  - `UIStore::set_theme()` method saves, applies, and updates the signal
  - `use_ui()` hook returns `Option<Signal<UIStore>>`
- `mod.rs` — exports `use_ui`, `ThemeMode`, `UIStore`, `UIStoreProvider` from auth_store and ui_store

### 8.10 `src/hooks/`

- `use_api_client.rs`: `use_api_client() -> Option<Signal<ApiClient>>`
- `use_auth.rs`: `use_auth() -> Option<AuthContext>`
- `use_characters.rs`: `use_characters()` and `use_characters_paginated(page, limit)` — return `(Signal<Vec<CharacterSummary>>, Signal<bool>, Signal<Option<String>>, Box<dyn Fn() + 'static>)` and paginated variant
- `use_teams.rs`: `use_teams()` and `use_teams_paginated(page, limit)`
- `use_favorites.rs`: `use_favorites()` and `use_favorites_paginated(page, limit)`

### 8.11 `src/components/`

- `mod.rs` — exports all component modules
- `home.rs` — `HomePage` acts as a redirect gate: redirects to `/characters` if authenticated, `/login` if not
- `layout/` — `Header` (nav links: Characters, Teams, Powers, Favorites, Rosters, ThemeSwitcher, Logout), `Footer`, `Sidebar`
- `common/` — `Button`, `InputField`, `Modal`, `Spinner`, `Skeleton`, `EmptyState`, `Collapsible`, `TabBar`, `Toast` (with `ToastProvider`, `ToastStore`, `ToastType`), `RequireAuth`, **`ThemeSwitcher`** (Light/Dark/System buttons with active state highlighting)
- `auth/` — `Login` and `Register` components with form validation and async API calls. Already-authenticated users redirect to `/characters`.
- `character/` — `CharacterList`, `CharacterDetail`, `CharacterCard`, `CharacterForm`
- `team/` — `TeamList`, `TeamCard`
- `power/` — `PowerList`, `PowerCard`
- `favorite/` — `FavoriteList`
- `roster/` — `RosterList`, `RosterDetail`

### 8.12 `src/components/common/theme_switcher.rs`

`ThemeSwitcher` component with `compact: Option<bool>` prop. Renders three buttons (Light, Dark, System) using the `ThemeMode` enum. The active selection is highlighted with `theme-btn-active` class. Shows a status icon (🌙/☀️/💻) reflecting the resolved theme. Uses `use_ui()` hook to access the `UIStore` signal. On click, calls `ui.write().set_theme(mode)` which saves to `localStorage`, applies the theme via `document::eval`, and updates the signal.

### 8.13 `manganis.toml`

```toml
[files]
directory = "assets"
output = "assets"
```

### 8.14 CSS Theming

**`assets/css/tokens/colors.css`**: Restructured with light theme as the base `:root`, dark theme as `:root[data-theme="dark"]`, and system theme using `@media (prefers-color-scheme: dark)` on `:root[data-theme="system"]`. All surface, border, text, and background variables are properly overridden in each theme. The `@media (prefers-color-scheme: light)` block for system theme is no longer needed since light is the base.

**`assets/css/components/theme-switcher.css`**: Styles for the theme switcher — `.theme-switcher` container, `.theme-btn` buttons, `.theme-btn-active` active state, `.theme-btn-sm` compact variant, `.theme-current-icon` status icon.

---

## 9. Database Migrations

**Path**: `migrations/`
**Format**: SQLx migrate format with timestamp-prefixed filenames

### 9.1 Migration Files (in order)

1. `20240101000000_create_users_table.sql` — users table with UUID PK, email UNIQUE, password_hash, role CHECK constraint, indexes
2. `20240101000001_create_teams_table.sql` — teams table with name UNIQUE
3. `20240101000002_create_characters_table.sql` — characters table with alignment/status CHECK constraints, affiliation_id FK to teams, GIN trigram index on alias
4. `20240101000003_create_powers_table.sql` — powers table with category CHECK constraint
5. `20240101000004_create_character_powers_table.sql` — junction table character_powers (composite PK, CASCADE deletes)
6. `20240101000005_create_appearances_table.sql` — appearances table with media_type CHECK, indexes
7. `20240101000006_create_favorites_table.sql` — favorites table (user_id, character_id composite PK, CASCADE)
8. `20240101000007_create_custom_rosters_table.sql` — custom_rosters table with user_id FK
9. `20240101000008_create_roster_characters_table.sql` — junction table roster_characters (composite PK)
10. `20240101000009_seed_data.sql` — Seeds: 3 teams, 8 powers, 12 characters, 12 appearances, character-power associations, 1 admin user, 2 favorites, 1 roster with 4 characters

### 9.2 SQL Schema Pattern

```sql
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

CREATE TABLE table_name (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- other columns
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_table_column ON table_name(column);
```

---

## 10. Configuration Files

### 10.1 `config/default.toml`

Default configuration for all sections: server, database, cache, auth, rate_limit, acme, logging.

### 10.2 `config/development.toml`

Overrides: workers=8, pool_size=20, logging level=debug, format=pretty.

### 10.3 `config/test.toml`

Overrides: port=0, database url=marvel_test, pool_size=5, jwt_secret=test-key, logging level=error.

### 10.4 `config/production.toml`

Production-specific overrides (create as needed).

---

## 11. Docker Setup

### 11.1 `installer/docker/docker-compose.yml`

Services: `postgres` (PostgreSQL 16, ports 5432, healthcheck), `api` (builds from Dockerfile, port 8080, env vars), `frontend` (builds from Dockerfile.frontend, port 8081, env var MARVEL_API_URL).

### 11.2 `installer/docker/Dockerfile`

Multi-stage: Rust latest builder → `cargo build --release -p marvel-api` → Ubuntu 24.04 runtime image with ca-certificates.

### 11.3 `installer/docker/Dockerfile.frontend`

Multi-stage: Rust builder with wasm32 target → `cargo build -p marvel-app --target wasm32-unknown-unknown --release` → `wasm-bindgen` → nginx:alpine serving static files.

---

## 12. Installation Scripts

### 12.1 `installer/install.sh`

Builds release API binary, copies to `/usr/local/bin/`, creates `/opt/marvel/config/`, copies config files, installs systemd service.

### 12.2 `installer/uninstall.sh`

Stops and disables systemd service, removes binaries and config directory.

### 12.3 `installer/systemd/marvel-api.service`

Systemd unit file: runs as `marvel` user, working directory `/opt/marvel`, environment `MARVEL_ENV=production`, `MARVEL_CONFIG_DIR=/opt/marvel/config`, `MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel`.

---

## 13. Justfile

Task runner with these commands:
- `build` — `cargo build --workspace`
- `release` — `cargo build --workspace --release`
- `check` — `cargo check --workspace`
- `check-all` — `cargo check --workspace --all-features`
- `test` — `cargo test --workspace`
- `test-core`, `test-domain`, `test-application`, `test-infrastructure`, `test-api` — per-crate tests
- `fmt` — `cargo fmt --all`
- `fmt-check` — `cargo fmt --all -- --check`
- `clippy` — `cargo clippy --workspace -- -D warnings`
- `clippy-all` — `cargo clippy --workspace --all-features -- -D warnings`
- `dev-api` — `cargo run -p marvel-api`
- `dev-api-watch` — `cargo watch -x "run -p marvel-api"`
- `dev-app` — `cargo run -p marvel-app --no-default-features --features desktop`
- `dev-app-web` — `cargo run -p marvel-app`
- `dev` — starts both API and frontend
- `migrate` — `sqlx migrate run`
- `migrate-test` — `MARVEL_ENV=test sqlx migrate run`
- `migrate-revert` — `sqlx migrate revert`
- `migrate-create` — `sqlx migrate add --source migrations <name>`
- `migrate-reset` — `sqlx database drop --force && sqlx migrate run`
- `docker-up` — `docker-compose -f installer/docker/docker-compose.yml up -d`
- `docker-down` — `docker-compose -f installer/docker/docker-compose.yml down`
- `docker-build` — `docker build -f installer/docker/Dockerfile -t marvel-app . --no-cache`
- `install` — `release` + copy binaries
- `uninstall` — remove binaries
- `offline-check` — `cargo check --workspace --features offline`
- `docs` — `cargo doc --workspace --no-deps --open`
- `ci` — `fmt-check clippy test`
- `clean` — `cargo clean`
- `rebuild` — `clean build`

---

## 14. Testing

### 14.1 Unit Tests

Every source file includes inline `#[cfg(test)] mod tests` with tests for:
- Constructors and factory methods
- Update/mutator methods
- Serde round-trip (serialize → deserialize → assert equality)
- Display and FromStr implementations
- Edge cases (empty strings, max length, invalid input)

### 14.2 Integration Tests

**Path**: `test/integration/`

- `conftest.rs` — Test helpers: `setup_test_db()` connects to `marvel_test` database, `build_test_state()` wires up all services for testing
- `character_api.rs` — Tests character entity creation and field assertions
- `team_api.rs` — Tests team entity creation
- `auth_api.rs` — Tests user entity creation
- `favorite_api.rs` — Tests favorite entity creation
- `roster_api.rs` — Tests roster entity creation

### 14.3 Test Fixtures

**Path**: `test/fixtures/` — JSON files for characters, powers, teams.

### 14.4 Test Commands

```bash
cargo test --workspace              # All tests
cargo test -p marvel-core           # Core tests only
cargo test -p marvel-domain         # Domain tests only
cargo test -p marvel-application    # Application tests only
cargo test -p marvel-infrastructure # Infrastructure tests only
cargo test -p marvel-api            # API tests only
```

---

## 15. Build & Verification

### 15.1 Prerequisites

- Rust 1.95.0+ (toolchain)
- PostgreSQL 16
- Docker + Docker Compose (optional, for containerized dev)
- `just` task runner
- `sqlx-cli` (for migrations: `cargo install sqlx-cli`)

### 15.2 Build Steps

```bash
# 1. Check compilation
cargo check --workspace

# 2. Format code
cargo fmt --all

# 3. Run clippy (warnings as errors)
cargo clippy --workspace -- -D warnings

# 4. Run all tests
cargo test --workspace

# 5. Build release binaries
cargo build --workspace --release
```

### 15.3 Development Workflow

```bash
# Start PostgreSQL
just docker-up

# Run migrations
just migrate

# Start API server (port 8080)
just dev-api

# Start frontend (desktop)
just dev-app

# Or start frontend (web)
just dev-app-web

# Full verification
just ci
```

### 15.4 Environment Setup

```bash
# Copy env template
cp .env.example .env

# Edit .env with your configuration
# Generate JWT secret: openssl rand -hex 32
```

---

## 16. Key Architectural Patterns

1. **Dependency Inversion**: Application layer defines traits (`CharacterRepository`, `PasswordHasher`, `TokenService`, `Cache`, `SessionStore`); infrastructure implements them.

2. **Entity Construction**: Every domain entity has `new()` (generates new `Id::new()`) and `with_id()` (for reconstructing from database rows).

3. **Value Object Validation**: Value objects (`Alias`, `RealName`, `Email`) validate in their `new()` constructor and return `Result<Self, String>`.

4. **Error Mapping**: Infrastructure layer errors (`RepositoryError`) are mapped to `AppError::database()` in the application layer. Auth errors map to `AppError::auth()`.

5. **Timestamp Management**: `Timestamp::now()` sets both created_at and updated_at. `Timestamp::touch()` updates only updated_at. Domain entity mutators call `timestamps.touch()`.

6. **Pagination**: `Paginated<T>` struct with `page`, `limit`, `total`, `data`, and helper methods (`total_pages()`, `has_next()`, `has_prev()`, `map()`).

7. **Service Pattern**: Each service wraps `Arc<dyn Repository>` and orchestrates business logic: validate → construct domain entity → call repository → enrich response → return DTO.

8. **Handler Pattern**: Each Salvo handler extracts state from depot, parses request, calls service, renders JSON response or error.

9. **Frontend API Client**: `ApiClient` mirrors backend DTOs with `String` fields, handles auth tokens, parses error responses.

10. **Feature Flags**: Infrastructure supports `moka-cache` (default), `redis-cache`, `dashmap-cache` (offline), `offline`. Frontend supports `web` (default), `desktop`, `ssr`.

11. **Theme Management**: `ThemeMode` enum with `Dark`/`Light`/`System` variants. `resolve()` checks system preference via `window.matchMedia`. `save()`/`load()` persist to `localStorage` (wasm32 only). `apply()` sets `data-theme` attribute on `<html>`. `UIStoreProvider` applies theme on mount via `use_signal` initializer (no-flash-on-load) and re-applies on theme change via `use_effect`. A separate `use_effect` sets up a `matchMedia` `change` listener for system preference changes. CSS uses `data-theme` attribute selectors with light as base, dark as override, and system using media queries.
