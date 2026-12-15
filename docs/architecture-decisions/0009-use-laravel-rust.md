# ADR-0009: Use Laravel-Rust as the Backend Framework

## Status

Accepted (2026-12). Supersedes [ADR-0007](0007-use-salvo-web-framework.md) and the driver/migration parts of [ADR-0003](0003-database-choice-postgresql.md).

## Context

The API was built on Salvo with SQLx for database access and `sqlx migrate` with `.sql` files for schema changes. That meant three separately configured pieces (web framework, database driver, migration CLI), a hand-written state-injection handler, and an external tool every developer and operator had to install.

Laravel-Rust 0.3 provides routing, middleware, dependency injection, a PostgreSQL database layer, migrations and console commands in one framework.

## Decision

`marvel-api` and `marvel-infrastructure` use **Laravel-Rust 0.3** (`laravel-rust` crate with the `database-postgres` feature, imported as `laravel`).

| Concern | Implementation |
|---------|----------------|
| Application setup | `bootstrap.rs` builds the app with `laravel::Application::configure()`: config, routing (`/api/v1` prefix), migrations, middleware, error handlers, services |
| Routing | `routes/api.rs`; protected routes are a group behind `auth_middleware` |
| Middleware | Functions annotated with `#[laravel::http::middleware]` (`rate_limit_middleware` global, `auth_middleware` on the protected group) |
| State / DI | `AppState` is registered as a singleton; handlers receive `Inject<AppState>` |
| Database | Repositories use `laravel::db::connection("default")` and the query builder |
| Migrations | Rust files in `migrations/`, embedded with `laravel::db::migrations!`, run with `marvel-api migrate` |
| Console | `migrate`, `migrate:status`, `migrate:fresh`, `make:migration`, `route:list`, `list` |

These stay as they were:

- PQC (ML-DSA / SLH-DSA) token auth, now as a Laravel-Rust middleware
- The `AppConfig` loader (`config` crate, TOML files plus `MARVEL_*` environment variables); framework settings come from `APP_*` variables and the `[laravel]` section
- Clean-architecture layering: domain stays pure, and application defines the traits that infrastructure implements

## Consequences

- **Pros**:
  - No migration tool to install; the binary carries its own migrations
  - Docker Compose can migrate on start (`marvel-api migrate --force && exec marvel-api`) instead of using Postgres `initdb` scripts, so upgrades apply too, not only first boot
  - Less glue code: DI and middleware come from the framework
  - `route:list` and `migrate:status` aid debugging

- **Cons**:
  - Migrations are **forward-only**; there is no revert
  - Migrations are compiled in, so adding one needs a rebuild or a new image
  - The framework requires Rust edition 2024 (`marvel-api`, `marvel-infrastructure`) and a recent toolchain
  - A young framework with a smaller ecosystem than Axum or Salvo
  - `make:migration` defaults to the framework's own path and naming, which differ from this repository's `migrations/` layout

## Alternatives Considered

- **Stay on Salvo + SQLx**: Worked, but kept three separate tools and the external migration CLI
- **Axum + SQLx**: Popular, but has the same separation of concerns and more middleware boilerplate
