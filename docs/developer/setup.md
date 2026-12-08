# Developer Setup Guide

This guide covers everything needed to set up a local development environment for the Marvel Character Manager application.

## Prerequisites

| Requirement | Minimum Version | Purpose |
|-------------|-----------------|---------|
| Rust | 1.100.1 | Backend and frontend compilation |
| Docker | 20.10+ | PostgreSQL containers |
| PostgreSQL | 16 | Database (via Docker or native) |
| sqlx CLI | 0.9+ | Database migrations |
| just | 1.0+ | Task runner |

### Installing Rust

```bash
# Install rustup (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install the required toolchain
rustup install 1.100.1
rustup default 1.100.1
```

### Installing just

```bash
# macOS
brew install just

# Ubuntu/Debian
sudo apt install just

# Or via cargo
cargo install just
```

### Installing sqlx CLI

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

### Installing Docker

- **macOS**: Download [Docker Desktop](https://www.docker.com/products/docker-desktop)
- **Ubuntu**: `sudo apt install docker.io docker-compose`
- **Windows**: Download [Docker Desktop](https://www.docker.com/products/docker-desktop)

## Cloning the Repository

```bash
git clone <repository-url>
cd 3-layer-application
```

## Setting Up PostgreSQL

### Option A: Docker (Recommended for Development)

```bash
just docker-up
```

This starts a PostgreSQL 16 container with:
- Database: `marvel`
- User: `marvel`
- Password: `marvel`
- Port: 5432

The migrations are mounted from the `migrations/` directory into the container's `/docker-entrypoint-initdb.d/`, so they run automatically on first start.

### Option B: Native PostgreSQL

```bash
# Install PostgreSQL 16
# macOS: brew install postgresql@16
# Ubuntu: sudo apt install postgresql-16

# Start PostgreSQL
pg_ctl -D /usr/local/var/postgres start

# Create database and user
createuser -s marvel
psql -c "ALTER USER marvel WITH PASSWORD 'marvel';"
createdb -O marvel marvel
createdb -O marvel marvel_test
```

## Setting Up Environment Variables

```bash
cp .env.example .env
```

Review and edit `.env` as needed. The key variables for development:

```bash
MARVEL_ENV=development
MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel
MARVEL_AUTH__PQC_ALGORITHM=ml-dsa
```

> **Note**: PQC signing keys are auto-generated at startup if not provided. For production, configure persistent keys via `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY`.

## Running Migrations

```bash
just migrate
```

This runs all pending migrations in the `migrations/` directory. The migrations create:

1. `users` table
2. `teams` table
3. `characters` table
4. `powers` table
5. `character_powers` junction table
6. `appearances` table
7. `favorites` table
8. `custom_rosters` table
9. `roster_characters` junction table
10. Seed data (teams, powers, characters, appearances, admin user, favorites, roster)

## Verifying Installation

```bash
# Check all crates compile
cargo check --workspace

# Check with desktop features
cargo check -p marvel-app --no-default-features --features desktop

# Check with web features
cargo check -p marvel-app --no-default-features --features web

# Run clippy
cargo clippy --workspace -- -D warnings

# Run all tests
cargo test --workspace
```

## Project Structure

```
crates/
├── marvel-core/          # Shared kernel: errors, types, constants
├── marvel-domain/        # Domain entities, value objects, enums
├── marvel-application/   # Application services, DTOs, validation, traits
├── marvel-infrastructure/ # PostgreSQL repos, cache, auth, config
├── marvel-api/            # Salvo backend server (presentation)
└── marvel-app/            # Dioxus frontend (presentation)
migrations/                 # SQL migration files
installer/                  # Docker, systemd, install scripts
test/                       # Integration tests
config/                     # TOML configuration files
docs/                       # Documentation
```

## Next Steps

- [How to run the application locally](run.md)
- [How to run tests](test.md)
- [How to build for production](build.md)
