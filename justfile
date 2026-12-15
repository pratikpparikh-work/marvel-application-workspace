#!/usr/bin/env just
# Marvel Character Application - Task Runner
# Usage: just <task> [args...]

# --- Environment ---
# Set MARVEL_ENV to control the environment (development, production, test)
export MARVEL_ENV := "development"

# --- Primary Tasks ---

# Build all crates (debug)
build:
    cargo build --workspace

# Build all crates (release)
release:
    cargo build --workspace --release

# Check all crates compile
check:
    cargo check --workspace

# Check with all features
check-all:
    cargo check --workspace --all-features

# Run all tests
test:
    cargo test --workspace

# Run tests for a specific crate
test-core:
    cargo test -p marvel-core

test-domain:
    cargo test -p marvel-domain

test-application:
    cargo test -p marvel-application

test-infrastructure:
    cargo test -p marvel-infrastructure

test-api:
    cargo test -p marvel-api

# Format all code
fmt:
    cargo fmt --all

# Format check
fmt-check:
    cargo fmt --all -- --check

# Run clippy on all crates
clippy:
    cargo clippy --workspace -- -D warnings

# Run clippy with all features
clippy-all:
    cargo clippy --workspace --all-features -- -D warnings

# --- Development ---

# Start the API server in development mode
dev-api:
    cargo run -p marvel-api

# Start the API server in development mode with auto-reload (requires cargo-watch)
dev-api-watch:
    cargo watch -x "run -p marvel-api"

# Start the Dioxus desktop app (dx bundles the CSS/assets; plain cargo run starts with no styles)
dev-app:
    dx serve --platform desktop -p marvel-app

# Start the Dioxus web dev server (requires dioxus-cli matching the dioxus version: cargo binstall dioxus-cli@0.8.0-alpha.4)
dev-app-web:
    dx serve --platform web -p marvel-app --port 3000

# --- CLI ---

# Build the CLI tool
cli-build:
    cargo build -p marvel-cli

# Run the CLI tool
cli:
    cargo run -p marvel-cli --

# Run the CLI with auto-reload (requires cargo-watch)
cli-watch:
    cargo watch -x "run -p marvel-cli"

# Start both API and frontend
dev:
    cargo run -p marvel-api &
    dx serve --platform desktop -p marvel-app

# --- Database ---

# Run database migrations
migrate:
    cargo run -p marvel-api -- migrate

# Run migrations in test database
migrate-test:
    MARVEL_ENV=test cargo run -p marvel-api -- migrate

# Show migration status (Laravel-Rust migrations only run forward; add a new migration to undo one)
migrate-status:
    cargo run -p marvel-api -- migrate:status

# Create a new migration file
migrate-create name="migration_name":
    cargo run -p marvel-api -- make:migration {{name}}

# Drop all tables and re-run migrations (dangerous!)
migrate-reset:
    cargo run -p marvel-api -- migrate:fresh

# Run end-to-end API flow checks against a running server (MARVEL_API_URL, default http://127.0.0.1:8080)
e2e:
    python3 -I test/e2e/api_flows.py

# Run sync endpoint checks against a running server (needs SUPERHERO_API_TOKEN in .env, DATABASE_URL for row counts)
e2e-sync:
    python3 -I test/e2e/sync_flows.py

# Sync release calendar data (movies, then comics) through a running API; needs an admin login
cli-sync-releases:
    cargo run -p marvel-cli -- releases sync-all

# Check the release endpoints against a running server (MARVEL_API_URL, default http://127.0.0.1:8080)
e2e-calendar:
    python3 -I test/e2e/calendar_flows.py

# List all registered routes
route-list:
    cargo run -p marvel-api -- route:list

# --- Docker ---

# Start only PostgreSQL via Docker Compose (for local development with `just dev-api`)
db-up:
    docker-compose -f installer/docker/docker-compose.yml up -d postgres

# Start the full containerized stack: PostgreSQL, API (runs pending migrations on start), nginx frontend
docker-up:
    docker-compose -f installer/docker/docker-compose.yml up -d

# Stop Docker Compose services
docker-down:
    docker-compose -f installer/docker/docker-compose.yml down

# Build Docker image
docker-build:
    docker build -f installer/docker/Dockerfile -t marvel-app .  --no-cache

# --- Installation ---

# Install the application (builds and copies binaries)
install: release
    cp target/release/marvel-api /usr/local/bin/
    cp target/release/marvel-app /usr/local/bin/

# Uninstall the application
uninstall:
    rm -f /usr/local/bin/marvel-api /usr/local/bin/marvel-app

# --- Offline Fallback (no network required for cached deps) ---
# Checks the build with marvel-infrastructure's `offline` feature (DashMap cache flag).
# Note: no code selects the cache by this flag yet; AppState always builds MokaCache.
offline-check:
    cargo check --workspace --features offline

# --- Documentation ---

# Open documentation in browser
docs:
    cargo doc --workspace --no-deps --open

# --- Full Verification (CI-style) ---

# Run all checks: fmt, clippy, test
ci: fmt-check clippy test

# --- Cleanup ---

# Clean build artifacts
clean:
    cargo clean

# Clean and rebuild
rebuild: clean build
