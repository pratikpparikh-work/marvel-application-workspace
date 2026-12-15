# Marvel Character Manager

A full-stack Rust application for managing Marvel characters, teams, powers, appearances, favorites, and custom rosters.

## Overview

Marvel Character Manager is a three-layer (clean/hexagonal) Rust workspace with a Laravel-Rust backend API and a Dioxus frontend (web + desktop). It provides full CRUD operations for characters, teams, powers, and appearances, along with user authentication (PQC tokens + Argon2id), favorites management, and custom roster creation.

## Quick Links

| Persona | Documentation |
|---------|--------------|
| **End User** | [User Guide](user/quick-start.md) · [App Tour](user/app-tour.md) · [Release Calendar](user/calendar.md) |
| **Developer** | [Developer Guide](developer/setup.md) |
| **Operator / SysAdmin** | [Operations Guide](operator/deployment.md) |
| **Architect / Reviewer** | [Architecture Overview](architecture/overview.md) |

## Feature Highlights

- **Character Management**: Browse, search, filter, create, edit, and delete characters with alias, real name, description, alignment, status, affiliation, and powers
- **Team Management**: Full CRUD for teams with character count tracking
- **Power Management**: Full CRUD for powers with category classification (physical, energy, mental, cosmic, tech)
- **Appearance Tracking**: Track character appearances across comics, films, TV shows, and games
- **Favorites**: Save favorite characters to a personal list
- **Custom Rosters**: Create custom rosters and add/remove characters
- **External API Sync**: Sync character data from SuperheroAPI into the local database via REST API or CLI
- **CLI Tool**: `marvel-cli` — Rust command-line tool for syncing characters via the API
- **Authentication**: PQC-based auth (ML-DSA-44/SLH-DSA) with Argon2id password hashing, access/refresh token flow
- **Role-Based Access**: Admin, moderator, and user roles
- **Rate Limiting**: Per-IP rate limiting (60 requests/minute + 10 burst)
- **Modern UI**: Command palette (⌘K), keyboard shortcuts, light/dark theme, undo toasts, character portraits — see the [App Tour](user/app-tour.md)
- **Release calendar**: Marvel movies and comics by day, week, month or year, tagged with your characters — see [Release Calendar](user/calendar.md)
- **Pagination**: All list endpoints support pagination with `page` and `limit` parameters
- **Filtering & Search**: Filter characters by team, power, alignment, media type; search by alias or real name

## Technology Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust 1.100.1+ |
| API Framework | Laravel-Rust 0.3 (routing, middleware, DB layer, migrations, console commands) |
| Frontend | [Dioxus 0.8.0-alpha.4](https://dioxuslabs.com) (web SSR + desktop) |
| Database | PostgreSQL 16 |
| Cache | Moka (wired into app state; not yet used by services) |
| Password Hashing | Argon2id |
| Authentication | PQC tokens (ML-DSA-44/SLH-DSA) |
| Database Access | Laravel-Rust database layer (PostgreSQL); forward-only Rust migrations embedded in `marvel-api` |
| Logging | tracing + tracing-subscriber |
| Config | config crate (TOML + env vars) |
| Task Runner | just |
| Containerization | Docker Compose |

## Getting Started

### For End Users

See the [Quick Start Guide](user/quick-start.md).

### For Developers

```bash
# Clone and set up
git clone <repo-url>
cd 3-layer-application
just db-up           # Start PostgreSQL only
just migrate         # Run migrations
just dev-api         # Start API server (port 8080)
just dev-app         # Start desktop frontend (dx serve)
# or
just dev-app-web     # Start web frontend (http://localhost:3000)
```

Or use the CLI tool for syncing characters:

```bash
just cli -- login --email user@example.com --password Password123
just cli -- sync --id 1
```

See the [Developer Setup Guide](developer/setup.md) for full instructions.

### For Operators

```bash
# Deploy with Docker Compose (PostgreSQL, API on 8080 with migrate-on-start, frontend on 8081)
just docker-up

# Or install as systemd service
./installer/install.sh
systemctl start marvel-api
```

See the [Deployment Guide](operator/deployment.md) for full instructions.

## Project Structure

```
crates/
├── marvel-core/          # Shared kernel: errors, types, constants
├── marvel-domain/        # Domain entities, value objects, enums
├── marvel-application/   # Application services, DTOs, validation, traits
├── marvel-infrastructure/ # PostgreSQL repos, cache, auth, config
├── marvel-api/            # Laravel-Rust backend server (presentation)
├── marvel-app/            # Dioxus frontend (presentation)
└── marvel-cli/            # Rust CLI tool for sync via API (clap + reqwest)
```

See the [Architecture Overview](architecture/overview.md) for details.

## License

MIT OR Apache-2.0
