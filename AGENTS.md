# AGENTS.md — Development Conventions

## Project Overview

Three-layer Marvel character management application in pure Rust:

- **marvel-core**: Shared kernel (errors, types, constants)
- **marvel-domain**: Domain entities, value objects, enums
- **marvel-application**: Application services, DTOs, validation, repository traits
- **marvel-infrastructure**: PostgreSQL repos (Laravel-Rust DB layer), Moka cache, Argon2, PQC tokens, SuperheroAPI client
- **marvel-api**: Laravel-Rust backend server (presentation); embeds the migrations in `migrations/`
- **marvel-app**: Dioxus frontend (presentation)
- **marvel-cli**: Rust CLI tool for syncing characters via API (clap + reqwest)

## Architecture Rules

1. **Dependency direction**: core → domain → application → infrastructure → api
2. **No upward dependencies**: Application never imports infrastructure; application defines traits, infrastructure implements them
3. **Domain has no infrastructure dependencies**: Pure Rust, no DB or HTTP crates
4. **All cross-crate types must be defined in core or domain**

## Build & Test

```bash
# Check all crates compile
cargo check --workspace

# Run all tests
cargo test --workspace

# Run clippy
cargo clippy --workspace -- -D warnings

# Format code
cargo fmt --all
```

## Task Runner

Use `just` for common tasks:
- `just build` — build all crates (debug)
- `just release` — build all crates (release)
- `just test` — run all tests
- `just clippy` — run clippy with warnings as errors
- `just fmt` — format all code
- `just migrate` — run database migrations (forward-only; `just migrate-status` to inspect)
- `just dev-api` — start API server in dev mode
- `just dev-app` / `just dev-app-web` — start the frontend via `dx serve` (desktop / web on port 3000)
- `just cli` — run the CLI tool
- `just cli-build` — build the CLI tool
- `just cli-sync-releases` — sync release calendar movies and comics (admin login)
- `just e2e-calendar` — check the release endpoints against a running server
- `just db-up` — start only PostgreSQL via Docker Compose
- `just docker-up` — start the full stack (PostgreSQL, API with migrate-on-start, frontend on 8081)

## Code Style

- Use `rustfmt` default formatting
- No comments unless explicitly needed for complex logic
- Use `tracing` for logging (info, warn, error levels)
- Use `thiserror` for error types
- Use `async_trait` for trait async methods
- Prefer `anyhow` for application-level error handling in main binaries

## Testing

- Unit tests: inline `#[cfg(test)]` modules
- Integration tests: `test/integration/` (not currently wired into a Cargo target) and `crates/marvel-api/tests/`
- End-to-end checks: `just e2e`, `just e2e-sync` against a running server
- Test database: `marvel_test` (separate from production)
- Each integration test uses a transaction that is rolled back

## Commit Messages

Use conventional commits:
- `feat:` — new feature
- `fix:` — bug fix
- `refactor:` — code refactoring
- `test:` — test additions
- `docs:` — documentation
- `chore:` — maintenance tasks

## Branch Naming

- `feature/<description>` — new features
- `fix/<description>` — bug fixes
- `docs/<description>` — documentation changes
