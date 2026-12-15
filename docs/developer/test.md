# Testing Guide

This guide covers the testing strategy and how to run tests for the Marvel Character Manager.

## Test Overview

The project uses Rust's built-in test framework with `tokio` for async tests. Tests are organized as:

| Type | Location | Description |
|------|----------|-------------|
| Unit tests | Inline `#[cfg(test)]` modules in source files | Test individual functions, methods, and types |
| Integration tests | `test/integration/` | Cross-crate tests. **Not wired into any Cargo target, so `cargo test` doesn't run them** |
| API tests | `crates/marvel-api/tests/transformation.rs` | In-process tests of the Laravel-Rust app using `laravel::testing` (e.g. health is public under `/api/v1`) |
| End-to-end | `test/e2e/*.py` | Python scripts that exercise a running server over HTTP |

## Running Tests

### All Tests

```bash
just test
# or
cargo test --workspace
```

### By Crate

```bash
just test-core          # marvel-core tests
just test-domain        # marvel-domain tests
just test-application   # marvel-application tests
just test-infrastructure # marvel-infrastructure tests
just test-api           # marvel-api tests
```

### Specific Test

```bash
# Run a specific test
cargo test -p marvel-core test_id_new

# Run tests matching a pattern
cargo test -p marvel-domain alignment

# Run with output visible
cargo test -- --nocapture
```

## Test Database

Integration tests use a separate database `marvel_test` to avoid interfering with development data.

### Configuration

The test database is configured in `config/test.toml`:

```toml
[server]
port = 0  # random port for test isolation

[laravel]
app_key = "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
app_url = "http://localhost"

[database]
url = "postgres://marvel:marvel@localhost/marvel_test"
pool_size = 5

[auth]
jwt_secret = "test-secret-key-for-testing-only-32-bytes"
jwt_expiry_seconds = 3600

[logging]
level = "error"
format = "pretty"

[external]
superhero_api_token = ""
```

### Setting Up the Test Database

```bash
# Create the test database
createdb -O marvel marvel_test

# Run migrations on the test database
just migrate-test
```

## Test Fixtures

Test fixtures are located in `test/fixtures/`:

| File | Description |
|------|-------------|
| `test/fixtures/characters.json` | Sample character data |
| `test/fixtures/teams.json` | Sample team data |
| `test/fixtures/powers.json` | Sample power data |

## Test Setup

The test infrastructure is in `test/conftest.rs`:

- `setup_test_db()` — Creates a database connection pool for tests
- `build_test_state()` — Builds the full application state (services, repos, cache, auth) for integration testing

## Running Tests with Specific Features

```bash
# Run tests with the offline feature enabled (compiles the DashMap code path; caching is not wired in yet)
cargo test -p marvel-infrastructure --features offline

# Run tests without default features
cargo test -p marvel-app --no-default-features --features desktop
```

## Unit Test Examples

### Core Tests (`marvel-core`)

Tests cover:
- `Id` creation, parsing, and display
- `Timestamp` creation and touch
- `Paginated` data structure (total_pages, has_next, has_prev, map)
- `ErrorCategory` status code mappings and display
- `AppError` constructors and category mappings
- Constants validation (page sizes, password limits, Argon2 params, etc.)

### Domain Tests (`marvel-domain`)

Tests cover:
- Enum serialization/deserialization (`Alignment`, `Status`, `Role`, `PowerCategory`, `MediaType`)
- Enum `FromStr` parsing (including alternate spellings)
- Enum `Display` formatting
- Enum default values
- Value object validation (`Alias`, `RealName`, `Email`)

### Application Tests (`marvel-application`)

Tests cover:
- Service layer business logic
- Validation rules
- DTO serialization/deserialization

### Infrastructure Tests (`marvel-infrastructure`)

Tests cover:
- Configuration loading
- Cache operations (Moka, DashMap)
- Password hashing and verification
- PQC token creation and validation (ML-DSA-44, SLH-DSA-SHAKE-128f)

## Integration Test Examples

### Auth API Tests (`test/integration/auth_api.rs`)

Tests user creation, email validation, and role assignment.

### Character API Tests (`test/integration/character_api.rs`)

Tests character creation with value objects and domain entities.

### Other Integration Tests

- `test/integration/team_api.rs` — Team CRUD operations
- `test/integration/favorite_api.rs` — Favorite management
- `test/integration/roster_api.rs` — Roster management

## End-to-End Checks

Two Python scripts (standard library only) exercise a **running** API:

```bash
# Start the stack first, e.g. just db-up && just migrate && just dev-api
just e2e        # test/e2e/api_flows.py: auth, CRUD, favorites, rosters, logout/revocation, error cases
just e2e-sync   # test/e2e/sync_flows.py: sync endpoints and database row counts
```

| Variable | Default | Used by |
|----------|---------|---------|
| `MARVEL_API_URL` | `http://127.0.0.1:8080` | both scripts |
| `DATABASE_URL` | `postgres://marvel:marvel@localhost/marvel` | `e2e-sync` (runs `psql` for row counts) |
| `SUPERHERO_API_TOKEN` in `.env` | — | `e2e-sync` (read from the repo's `.env`; redacted in output) |

Each script prints a pass/fail line per check and exits non-zero on failure. They register throwaway users (`e2e-…@example.com`, `sync-…@example.com`).

## API Tests

```bash
just test-api   # includes crates/marvel-api/tests/transformation.rs
```

These build the app with `bootstrap::application(config).create()` using `config/test.toml` and call routes in-process.

## Testing Sync Functionality

The sync endpoints (`GET /sync/id/{id}` and `GET /sync/search?q={query}`) pull data from the external SuperheroAPI. Testing these requires a valid API token.

### Prerequisites

- A valid SuperheroAPI access token (set `MARVEL_EXTERNAL__SUPERHERO_API_TOKEN` in `.env`)
- The API server running with database migrations applied

### Manual Testing via curl

```bash
# 1. Start the API server
just dev-api

# 2. Login to get an access token
TOKEN=$(curl -s -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@marvel-app.example.com","password":"your-password"}' \
  | jq -r .access_token)

# 3. Sync a single character (ID 1 = A-Bomb in SuperheroAPI)
curl -s http://localhost:8080/api/v1/sync/id/1 \
  -H "Authorization: Bearer $TOKEN" | jq .

# 4. Search and sync multiple characters
curl -s "http://localhost:8080/api/v1/sync/search?q=spider" \
  -H "Authorization: Bearer $TOKEN" | jq .

# 5. Verify characters were stored in PostgreSQL
psql -U marvel -d marvel -c "SELECT alias, real_name, alignment FROM characters ORDER BY created_at DESC LIMIT 10;"
```

### Testing via the CLI

```bash
# Login
just cli -- login --email admin@marvel-app.example.com --password your-password

# Sync a single character
just cli -- sync --id 1

# Search and sync
just cli -- search --query "spider"

# List results
just cli -- list --search "spider"
```

### Unit Tests

The CLI crate includes unit tests for API response deserialization:

```bash
cargo test -p marvel-cli
```

These tests verify that JSON responses from the API are correctly parsed into the CLI's data structures, without requiring a running server.

## CI Verification

The CI pipeline runs:

```bash
just ci
# Equivalent to:
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

## Test Best Practices

1. **Unit tests**: Keep tests in the same file as the code being tested, in a `#[cfg(test)] mod tests` block
2. **Integration tests**: Use `test/conftest.rs` helpers for setup (and add a `[[test]]` target if they should run with `cargo test`)
3. **Database tests**: Use the `marvel_test` database; each test should be independent
4. **Async tests**: Use `#[tokio::test]` for async test functions
5. **Assertions**: Use descriptive assertion messages for complex checks
