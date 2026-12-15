# Roadmap

This document outlines the current state, planned features, and long-term vision for the Marvel Character Manager.

## Current State (MVP)

The application is at a Minimum Viable Product (MVP) stage with full CRUD functionality for all core entities.

### Completed Features

| Feature | Status | Notes |
|---------|--------|-------|
| User registration & login | ✅ | PQC tokens (ML-DSA-44) + Argon2id |
| Logout / token revocation | ✅ | Revoked token hashes stored in `revoked_tokens` |
| Token refresh | ✅ | 7-day refresh tokens |
| Character CRUD | ⚠️ | Read, update, delete. No `POST /characters` route yet; characters come from sync and seed data |
| Character images | ✅ | `image_url` imported by SuperheroAPI sync; shown as portraits in the UI |
| SuperheroAPI sync | ✅ | By ID or search, idempotent on `external_id`; also via `marvel-cli` |
| Character search | ✅ | By alias/real name |
| Character filtering | ✅ | By team, power, alignment, media type |
| Character powers | ✅ | View associated powers |
| Team CRUD | ✅ | Full create, read, update, delete |
| Power CRUD | ✅ | Full create, read, update, delete |
| Appearance management | ✅ | Create, read, update, delete |
| Favorites | ✅ | Add/remove characters, list favorites |
| Custom rosters | ✅ | Create, list, add/remove characters, delete |
| Pagination | ✅ | Page + limit (max 100) |
| Rate limiting | ✅ | Per-IP, 60/min + 10 burst (config not yet applied) |
| Caching | ⚠️ | Moka cache constructed but not used by services |
| Database migrations | ✅ | Laravel-Rust forward-only Rust migrations with seed data; run on API container start |
| Docker deployment | ✅ | Docker Compose (postgres, api, frontend) |
| Systemd deployment | ✅ | Install script + service file |
| Web frontend | ✅ | Dioxus WASM (`dx serve`, port 3000) |
| Desktop frontend | ✅ | Dioxus desktop (`dx serve --platform desktop`) |
| Modern UI | ✅ | Command palette, shortcuts, light/dark theme, undo toasts, team and roster detail pages |
| Health check | ✅ | `GET /api/v1/health`, with release sync freshness |
| Release calendar | ✅ | Movies (curated list + OMDb) and comics (file import) by day, 3 days, work week, week, month and year; character tagging; sync failsafes. See [plan](release-calendar.md) and [ADR 0010](../architecture-decisions/0010-release-data-sources.md) |
| Structured logging | ✅ | JSON/Pretty format, configurable level |
| Error handling | ✅ | Structured error responses with codes |
| ACME/TLS | ❌ | Settings exist, not implemented; terminate TLS at a reverse proxy |

### Seeded Data

The application ships with seed data including:
- 3 teams (Avengers, X-Men, Guardians of the Galaxy)
- 8 powers (Super Strength, Flight, Energy Blast, etc.)
- 12 characters (Spider-Man, Iron Man, Captain America, etc.)
- 12 appearances
- 24 character-power associations
- 1 admin user
- 2 favorites
- 1 roster with 4 characters

---

## Short-Term Goals (Next Release)

### RBAC Enforcement

- **Status**: Not started
- **Description**: Enforce role-based access control at the handler level
- **Details**: Currently, all authenticated users have access to all endpoints. The `AuthUser` extractor provides role information, but handlers do not check roles.
- **Impact**: Medium — security improvement

### Cache Invalidation

- **Status**: Not started
- **Description**: Invalidate cache entries when data is modified
- **Details**: Currently, cache entries expire by TTL only (5 minutes). After updating a character, the old data may be served from cache.
- **Impact**: Medium — data consistency improvement

### Prometheus Metrics

- **Status**: Not started
- **Description**: Expose Prometheus-compatible metrics endpoint
- **Details**: Expose request counts, response times, error rates, cache hit/miss rates
- **Impact**: Medium — observability improvement

### Structured Logging Improvements

- **Status**: Not started
- **Description**: Add request IDs, structured fields for better log correlation
- **Details**: Include request ID in logs, add user ID to auth-related logs
- **Impact**: Low — developer experience

### CORS Configuration

- **Status**: Not started
- **Description**: Make CORS configurable for production
- **Details**: Currently allows all origins; should be restricted in production
- **Impact**: Low — security improvement

---

## Medium-Term Goals (Future Releases)

### Pagination UI

- **Status**: Not started
- **Description**: Add pagination controls to the frontend UI
- **Details**: Next/previous page buttons, page number display, items per page selector
- **Impact**: Medium — user experience

### Search Improvements

- **Status**: Not started
- **Description**: Enhanced search with debouncing, autocomplete, and advanced filters
- **Details**: Search-as-you-type with debounced API calls, filter sidebar
- **Impact**: Medium — user experience

### Appearance Management UI

- **Status**: Not started
- **Description**: Full UI for managing character appearances
- **Details**: List, create, edit, delete appearances from the character detail page
- **Impact**: Medium — feature completeness

### Team Detail Page

- **Status**: Not started
- **Description**: Dedicated team detail page with character list
- **Details**: View team details, see associated characters, edit team
- **Impact**: Medium — feature completeness

### Power Detail Page

- **Status**: Not started
- **Description**: Dedicated power detail page
- **Details**: View power details, see associated characters
- **Impact**: Medium — feature completeness

### Character Image Upload

- **Status**: Partly done
- **Description**: Upload and display character images
- **Details**: Synced characters already get `image_url` from SuperheroAPI and the UI shows them. Still missing: an upload endpoint and image storage for non-synced characters
- **Impact**: Medium — feature completeness

### User Profile Management

- **Status**: Not started
- **Description**: Users can view and edit their profile
- **Details**: View email, role, change password
- **Impact**: Low — feature completeness

---

## Long-Term Goals (Future Vision)

### Mobile App

- **Status**: Not started
- **Description**: Native mobile app using Dioxus mobile target
- **Details**: iOS and Android apps sharing the same Rust codebase
- **Impact**: High — new platform

### GraphQL API

- **Status**: Not started
- **Description**: GraphQL endpoint alongside REST API
- **Details**: Use `async-graphql` crate, allow flexible queries
- **Impact**: High — API flexibility

### Multi-Region Deployment

- **Status**: Not started
- **Description**: Deploy to multiple regions for global users
- **Details**: Database replication, CDN for static assets, regional API instances
- **Impact**: High — scalability

### WebSocket Support

- **Status**: Not started
- **Description**: Real-time updates via WebSocket
- **Details**: Notify users of changes in real-time (e.g., new favorites, roster updates)
- **Impact**: Medium — user experience

### Kubernetes Deployment

- **Status**: Not started
- **Description**: Kubernetes manifests and Helm charts
- **Details**: Deploy to Kubernetes clusters with autoscaling
- **Impact**: High — operational scalability

### Advanced Analytics

- **Status**: Not started
- **Description**: Analytics dashboard for character usage, user activity
- **Details**: Track character views, favorites, roster creations
- **Impact**: Medium — insights

### CI/CD Pipeline

- **Status**: Not started
- **Description**: Automated testing, building, and deployment
- **Details**: GitHub Actions workflow for CI/CD
- **Impact**: High — development velocity

---

### Release Calendar Follow-ups

- Metron comic adapter once an account exists (ADR 0010)
- Quarterly `movies.toml` update (`marvel-cli releases discover --year N` lists candidates)
- Scheduled syncs (cron or the Laravel-Rust scheduler) instead of manual CLI runs
- iCal export of a filtered view

## Technical Debt

| Item | Description | Priority |
|------|-------------|----------|
| RBAC not enforced | Roles not checked at handler level | High |
| No cache invalidation | Cache entries expire by TTL only | Medium |
| Missing `POST /characters` | No way to create a character except sync; `ApiClient::create_character` is unused | Medium |
| Config not applied | `rate_limit`, `cache`, `server.workers`, `acme` settings are loaded but unused | Medium |
| Cache unused | `MokaCache` is built but no service reads or writes it | Medium |
| Revoked tokens never purged | `revoked_tokens` grows until cleaned by hand | Low |
| Ephemeral PQC keys by default | Restart logs everyone out; multi-instance needs persistent keys | High |
| Integration tests not wired | `test/integration/*.rs` isn't part of any Cargo target | Medium |
| Seeded admin password | Placeholder hash, not a real password | High |
| No explicit CORS handling | Relies on framework defaults | Medium |
| No request IDs | Log correlation is difficult | Low |
| No health check for dependencies | Only checks database | Low |

---

## Release Schedule

| Release | Target | Key Features |
|---------|--------|-------------|
| v0.2.0 | TBD | RBAC enforcement, cache invalidation, Prometheus metrics |
| v0.3.0 | TBD | Pagination UI, search improvements, appearance UI |
| v0.4.0 | TBD | Team/Power detail pages, character images |
| v1.0.0 | TBD | Production-ready, all MVP features complete |
| v2.0.0 | TBD | GraphQL API, mobile app, Kubernetes deployment |
