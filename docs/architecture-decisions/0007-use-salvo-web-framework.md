# ADR-0007: Use Salvo as Web Framework

## Status

Superseded by [ADR-0009](0009-use-laravel-rust.md) (2026-12). The API now runs on Laravel-Rust; this record is kept for history.

## Context

The application needs a web framework for the backend API server that:
- Is written in Rust
- Has async support
- Provides routing, middleware, and request handling
- Integrates with SQLx
- Supports PQC token authentication middleware
- Has good performance

## Decision

We will use **Salvo** as the web framework for the API server.

### Key Components

- **Router**: Hierarchical routing with middleware support
- **Middleware**: `Hoop` system for request/response processing
- **Handlers**: `#[handler]` attribute macro for request handlers
- **Extractors**: Type-safe request parameter extraction
- **Response**: JSON rendering via `Json()` wrapper

### Middleware Stack

1. `LoggingMiddleware` — Structured logging via tracing
2. `StateHandler` — Injects `AppState` into request depot
3. `RateLimitMiddleware` — Per-IP rate limiting
4. `AuthMiddleware` — PQC bearer token validation

### Router Structure

The router is defined in `crates/marvel-api/src/app.rs` with a hierarchical structure:

```
api/v1/
├── auth/    (register, login, refresh, logout)
├── health   (health check)
├── characters/{id}/powers
├── teams/{id}
├── powers/{id}
├── appearances/{id}
├── characters/{character_id}/appearances
├── favorites/{character_id}
└── rosters/{id}/characters/{character_id}
```

## Consequences

- **Pros**:
  - Native async/await support
  - Clean middleware system
  - Good integration with the Rust ecosystem
  - Active development and community
  - Built-in support for rate limiting

- **Cons**:
  - Smaller ecosystem compared to Actix or Rocket
  - Less documentation and community resources
  - Newer framework (fewer production case studies)

## Alternatives Considered

- **Actix Web**: Mature and fast, but macro-heavy and steeper learning curve
- **Rocket**: Elegant API but historically had sync-only support
- **Axum**: Excellent but requires more boilerplate for middleware
- **Warp**: Functional style, but less flexible for complex routing
