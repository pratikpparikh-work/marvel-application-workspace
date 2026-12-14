# ADR-0003: PostgreSQL as Primary Database

## Status

Accepted. The driver and migration tooling (SQLx) were superseded by [ADR-0009](0009-use-laravel-rust.md): the database layer and migrations now come from Laravel-Rust. The choice of PostgreSQL 16 stands.

## Context

The application needs a reliable, feature-rich database that supports:
- ACID transactions
- Complex queries with joins
- Full-text search (trigram matching)
- JSON support
- UUID primary keys
- Check constraints for data integrity

## Decision

We will use **PostgreSQL 16** as the primary database with **SQLx** as the async Rust driver.

### Key Features Used

1. **UUID primary keys**: `gen_random_uuid()` for all entity IDs
2. **Check constraints**: Enforce valid enum values at the database level (alignment, status, role, category, media_type)
3. **Foreign keys with CASCADE/SET NULL**: Maintain referential integrity
4. **GIN trigram index**: `pg_trgm` extension for fuzzy text search on character aliases
5. **SQLx migrations**: Version-controlled schema migrations via `sqlx migrate`

### Extensions

- `uuid-ossp`: UUID generation
- `pg_trgm`: Trigram matching for fuzzy search

## Consequences

- **Pros**:
  - Strong data integrity guarantees
  - Powerful querying capabilities
  - Good async support via SQLx
  - Migration tooling built-in
  - Trigram search for character names
  - Widely used and well-documented

- **Cons**:
  - Not embedded (requires a running PostgreSQL instance)
  - More operational overhead than SQLite
  - SQLx compile-time query checking requires a database connection

## Alternatives Considered

- **SQLite**: Simpler but lacks the concurrency and features needed for production
- **MySQL**: Good alternative but PostgreSQL has better extension support and type safety
- **MongoDB**: Document database, but relational model fits this domain better

## References

- [PostgreSQL Documentation](https://www.postgresql.org/docs/16/)
- [SQLx Documentation](https://docs.rs/sqlx/)
