# ADR-0005: Cache Strategy

## Status

Accepted

## Context

The application needs a caching layer to reduce database load for frequently accessed data. The cache should be:
- Configurable (support multiple backends)
- Have TTL-based expiration
- Support pattern-based invalidation
- Work in both single-instance and distributed deployments

## Decision

We will use a **cache abstraction trait** with multiple implementations:

### Default: Moka (In-Memory)

- **Library**: `moka` crate with `future` feature
- **Use case**: Single-instance deployments (development, small production)
- **TTL**: 300 seconds (5 minutes)
- **Max capacity**: 10,000 entries
- **Configuration**: `MARVEL_CACHE__TYPE=moka`

### Fallback: DashMap (Offline Mode)

- **Library**: `dashmap` crate
- **Use case**: When Moka is not available (minimal dependencies)
- **Feature flag**: `offline`
- **Configuration**: `cargo build --features offline`

### Cache Trait

```rust
#[async_trait]
pub trait Cache: Send + Sync + 'static {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T>;
    async fn set<T: Serialize + Sync>(&self, key: &str, value: &T, ttl: Duration) -> Result<(), String>;
    async fn evict(&self, key: &str) -> Result<(), String>;
    async fn clear_pattern(&self, pattern: &str) -> Result<(), String>;
    async fn clear_all(&self) -> Result<(), String>;
}
```

### Cache Keys

Pattern: `{entity-type}:{id}` (e.g., `character:550e8400-e29b-41d4-a716-446655440000`)

## Consequences

- **Pros**:
  - Configurable backend (no code changes needed to switch)
  - TTL-based expiration prevents stale data indefinitely
  - Pattern-based invalidation for bulk cache clearing
  - Moka provides excellent performance for single-instance

- **Cons**:
  - Cache invalidation on writes is not implemented (entries expire by TTL)
  - Memory usage increases with cache size

## Known Limitations

1. **No write-through invalidation**: Cache entries are not invalidated when data is updated. They expire based on TTL.
2. **No cache warming**: Cache is populated on first access, not pre-loaded.
3. **No distributed cache metrics**: Hit/miss rates are not exposed.

## Alternatives Considered

- **No cache**: Simpler but higher database load
- **Database-level caching**: PostgreSQL has built-in caching, but application-level cache reduces query overhead further
- **CDN caching**: Not applicable for API responses with authentication
