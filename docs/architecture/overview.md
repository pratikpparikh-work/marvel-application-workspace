# Architecture Overview

This document describes the high-level architecture of the Marvel Character Manager application.

## Architecture Style

The application follows a **3-layer Clean/ hexagonal architecture** with strict unidirectional dependency flow:

```
┌─────────────────────────────────────────────────────────┐
│                    Presentation Layer                    │
│  marvel-api (Laravel-Rust)   marvel-app (Dioxus UI)      │
├─────────────────────────────────────────────────────────┤
│                    Application Layer                     │
│  marvel-application (services, DTOs, traits)             │
├─────────────────────────────────────────────────────────┤
│                    Domain Layer                          │
│  marvel-domain (entities, value objects, enums)          │
├─────────────────────────────────────────────────────────┤
│                    Shared Kernel                         │
│  marvel-core (errors, types, constants)                   │
└─────────────────────────────────────────────────────────┘
```

Plus supporting infrastructure:

```
┌─────────────────────────────────────────────────────────┐
│                  Infrastructure Layer                   │
│  marvel-infrastructure (PostgreSQL, cache, auth)        │
└─────────────────────────────────────────────────────────┘
```

## Crates

| Crate | Layer | Responsibility |
|-------|-------|----------------|
| `marvel-core` | Shared Kernel | Errors (`AppError`, `AppResult`), types (`Id`, `Paginated`, `Timestamp`, `Layer`), constants |
| `marvel-domain` | Domain | Entities (`Character`, `Team`, `Power`, `User`, `Favorite`, `Roster`, `Appearance`, `RosterCharacter`), value objects (`Alias`, `RealName`, `Email`), enums (`Alignment`, `Status`, `Role`, `PowerCategory`, `MediaType`) |
| `marvel-application` | Application | Services (`CharacterService`, `TeamService`, `PowerService`, `AuthService`, `FavoriteService`, `RosterService`, `AppearanceService`, `SyncService`), DTOs, queries, traits (repository, cache, auth), validation |
| `marvel-infrastructure` | Infrastructure | PostgreSQL repositories (Laravel-Rust DB layer), revoked-token store, Moka/DashMap cache implementations, Argon2 password hasher, PQC token service, SuperheroAPI client, `AppConfig` |
| `marvel-api` | Presentation (backend) | Laravel-Rust application (`bootstrap.rs`), routes (`routes/api.rs`), HTTP handlers, middleware (auth, rate limiting), tracing setup, embedded migrations |
| `marvel-app` | Presentation (frontend) | Dioxus web/desktop application, API client, state management, UI components |
| `marvel-cli` | Presentation (CLI) | Rust CLI tool using clap + reqwest for syncing characters via the API |

## Dependency Direction

```
marvel-core ← marvel-domain ← marvel-application ← marvel-infrastructure ← marvel-api
                                         ↖___________________________________/
                                         (marvel-api also uses application services directly)

marvel-app  (standalone Dioxus client: own API types, calls the API over HTTP)
marvel-cli  (standalone client: clap + reqwest, calls the API over HTTP)
```

### Rules

1. **No upward dependencies**: Application never imports infrastructure; application defines traits (repositories, token service, hasher, external API), infrastructure implements them
2. **Domain has no infrastructure dependencies**: Pure Rust, no DB or HTTP crates
3. **All cross-crate types must be defined in core or domain**

## Key Technologies

| Concern | Technology | Crate |
|---------|-----------|-------|
| Web Framework | Laravel-Rust 0.3 | `laravel-rust` (crate imported as `laravel`) |
| Frontend | Dioxus 0.8.0-alpha.4 | `dioxus`, `dioxus-desktop` |
| Database | PostgreSQL 16 | Laravel-Rust database layer (`database-postgres` feature) |
| Migrations | Forward-only Rust migrations embedded at build time | `laravel::db::migrations!` |
| Cache | Moka (constructed in `AppState`, not yet used by services) | `moka`, `dashmap` |
| Password Hashing | Argon2id | `argon2` |
| Authentication | PQC tokens (ML-DSA-44/SLH-DSA) | `ml-dsa`, `slh-dsa`, `ml-kem` |
| Configuration | config crate | `config` |
| Environment | dotenvy | `dotenvy` |
| HTTP Client | reqwest | `reqwest` |
| Logging | tracing | `tracing`, `tracing-subscriber` |
| CLI | clap | `clap` |
| Task Runner | just | `just` |
| Containerization | Docker Compose | Docker |

## Request Flow

### API Request Flow

```
1. HTTP Request (Laravel-Rust server, /api/v1 prefix)
   ↓
2. rate_limit_middleware (global, per-IP: 60/min + 10 burst)
   ↓
3. Router (routes/api.rs)
   ↓
4. auth_middleware (protected group only: verifies the PQC bearer token,
   checks revoked_tokens, inserts AuthUser into request extensions)
   ↓
5. Handler (e.g., character_handler::list) — AppState injected with Inject<AppState>
   ↓
6. Service Layer (e.g., CharacterService::list)
   ↓
7. Repository Layer (e.g., PostgresCharacterRepository::find_all)
   ↓
8. Database (PostgreSQL via laravel::db)
   ↓
9. Response (JSON); errors mapped by handlers/error.rs
```

### Frontend Request Flow

```
1. User interacts with Dioxus UI
   ↓
2. use_effect hook triggers API call via ApiClient
   ↓
3. ApiClient (reqwest) sends HTTP request to API
   ↓
4. API processes request (see API Request Flow above)
   ↓
5. Response received by ApiClient
   ↓
6. Signal updated, UI re-renders
```

## Data Flow

### Write Operations (Create/Update/Delete)

```
1. Frontend sends POST/PUT/DELETE to API
   ↓
2. API handler validates input
   ↓
3. Service layer applies business logic
   ↓
4. Repository layer executes SQL (INSERT/UPDATE/DELETE)
   ↓
5. Response sent back to frontend
```

### Read Operations

```
1. Frontend sends GET to API
   ↓
2. API handler extracts query parameters
   ↓
3. Service layer calls repository
   ↓
4. Repository queries the database (no caching today; see [Caching](caching.md))
   ↓
5. Response sent back to frontend
```

## Layer Responsibilities

### Core Layer

- **Purpose**: Shared kernel with no dependencies on other project crates
- **Contains**: Error types, core types (Id, Paginated, Timestamp), constants
- **Key files**: `constants.rs`, `error.rs`, `types.rs`

### Domain Layer

- **Purpose**: Business domain model
- **Contains**: Entities, value objects, enums
- **Rules**: No infrastructure dependencies, pure Rust
- **Key files**: `models/`, `enums/`, `value_objects/`

### Application Layer

- **Purpose**: Application-specific business logic
- **Contains**: Services, DTOs, queries, repository/auth/cache traits
- **Rules**: Defines traits that infrastructure implements
- **Key files**: `services/`, `dtos/`, `queries/`, `traits/`

### Infrastructure Layer

- **Purpose**: Implementation of abstractions defined in application layer
- **Contains**: PostgreSQL repositories, cache implementations, auth services
- **Rules**: Implements application traits, depends on all inner layers
- **Key files**: `persistence/`, `cache/`, `auth/`, `config/`

### Presentation Layer (API)

- **Purpose**: HTTP API server
- **Contains**: Route definitions, request handlers, middleware
- **Rules**: Depends on all inner layers, uses the Laravel-Rust framework
- **Key files**: `main.rs`, `bootstrap.rs`, `state.rs`, `routes/api.rs`, `handlers/`, `middleware/`, `extractors/`

### Presentation Layer (Frontend)

- **Purpose**: User interface
- **Contains**: Dioxus components, API client, state management
- **Rules**: Standalone; defines its own API types in `api/types.rs` and talks to the API over HTTP
- **Key files**: `app.rs`, `routes.rs`, `components/`, `api/`, `hooks/`, `stores/` (auth, UI, library with undo), `util.rs`

## Cross-Cutting Concerns

### Configuration

Configuration is loaded from:
1. TOML files (`config/default.toml` + `config/{env}.toml`, directory from `MARVEL_CONFIG_DIR`)
2. Environment variables (`MARVEL_*` prefix, `__` as separator)
3. Plain overrides: `DATABASE_URL`, `JWT_SECRET`, `SUPERHERO_API_TOKEN`

The Laravel-Rust framework also reads `APP_KEY`, `APP_URL`, `APP_HOST` and `APP_PORT`.

### Logging

Uses `tracing` with structured logging. Log level and format are configurable.

### Error Handling

All errors map to `AppError` with an `ErrorCategory` that determines the HTTP status code:
- `NotFound` → 404
- `ValidationError` → 400
- `Unauthorized` → 401
- `Forbidden` → 403
- `Conflict` → 409
- `RateLimited` → 429
- `Internal` (and variants) → 500

## See Also

- [Data Model](data-model.md)
- [API Contract](api-contract.md)
- [Authentication](auth.md)
- [Caching](caching.md)
- [Deployment](deployment.md)
