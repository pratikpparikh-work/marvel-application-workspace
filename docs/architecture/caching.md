# Caching Strategy

This document describes the caching architecture and implementation.

## Overview

The application uses a cache abstraction layer to support multiple cache backends. The cache is used to store frequently accessed data and reduce database load.

## Current Status

The cache abstraction and two implementations exist, but **caching is not wired into any request path yet**:

| Piece | Status |
|-------|--------|
| `Cache` trait (`marvel-application`) | Implemented |
| `MokaCache`, `DashMapCache` (`marvel-infrastructure`) | Implemented, unit-tested |
| `AppState.cache` | Built as `MokaCache::with_default_ttl(max_capacity)` in `crates/marvel-api/src/state.rs` |
| Services / repositories | Do **not** read or write the cache; every request hits PostgreSQL |
| `cache.type`, `cache.ttl_seconds` settings | Not applied (always Moka, built-in default TTL) |
| `offline` / `dashmap-cache` features | Declared on `marvel-infrastructure`; nothing selects the cache by them |

The sections on key strategy and cache-aside usage below describe the **intended design** for when caching is wired in.

## Cache Trait

The `Cache` trait is defined in `crates/marvel-application/src/traits/cache.rs`:

```rust
#[async_trait]
pub trait Cache: Send + Sync + 'static {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T>;
    async fn set<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> Result<(), String>;
    async fn evict(&self, key: &str) -> Result<(), String>;
    async fn clear_pattern(&self, pattern: &str) -> Result<(), String>;
    async fn clear_all(&self) -> Result<(), String>;
}
```

### Methods

| Method | Description |
|--------|-------------|
| `get<T>` | Retrieve a value by key, deserialized as type T |
| `set<T>` | Store a value with a TTL (time-to-live) |
| `evict` | Remove a single key |
| `clear_pattern` | Remove all keys matching a pattern |
| `clear_all` | Clear all cache entries |

## Cache Implementations

### MokaCache (Default)

Located at `crates/marvel-infrastructure/src/cache/moka_cache.rs`.

**Description**: In-memory cache using the Moka library with async support.

**Configuration**:

| Parameter | Default | Description |
|-----------|---------|-------------|
| `max_capacity` | 10,000 | Maximum number of entries |
| `ttl` | 300 seconds (5 minutes) | Time-to-live for entries |

**Usage**:

```rust
let cache = MokaCache::with_default_ttl(config.cache.max_capacity);
// or
let cache = MokaCache::new(config.cache.max_capacity, Duration::from_secs(config.cache.ttl_seconds));
```

**Pros**:
- No external dependencies
- Fast (in-memory)
- Simple to configure

**Cons**:
- Not shared across multiple server instances
- Cache is lost on server restart

### DashMapCache (Offline Mode)

Located at `crates/marvel-infrastructure/src/cache/dashmap_cache.rs`.

**Description**: Fallback cache using DashMap for offline mode (when Moka is not available).

**Usage**: Intended to be selected by the `offline` feature flag (not wired up yet):

```bash
cargo build --workspace --features offline
```

## Cache Key Strategy (planned)

Cache keys follow the pattern: `{entity-type}:{id}`

| Entity Type | Key Pattern | Example |
|-------------|-------------|---------|
| Character | `character:{id}` | `character:550e8400-e29b-41d4-a716-446655440000` |
| Team | `team:{id}` | `team:550e8400-e29b-41d4-a716-446655440001` |
| Power | `power:{id}` | `power:550e8400-e29b-41d4-a716-446655440010` |
| User | `user:{id}` | `user:550e8400-e29b-41d4-a716-446655440000` |

## Cache TTL

| Setting | Default | Description |
|---------|---------|-------------|
| `MARVEL_CACHE__TTL_SECONDS` | 300 (5 minutes) | Time-to-live for cache entries |
| `MARVEL_CACHE__MAX_CAPACITY` | 10000 | Maximum number of cached entries |

## Cache Usage in Services (planned)

### Read Operations

The typical cache-aside pattern is used:

```
1. Check cache for key
2. If cache hit → return cached value
3. If cache miss → query database
4. Store result in cache with TTL
5. Return result
```

### Write Operations

> **Important**: The current implementation does NOT invalidate cache entries on write operations (create, update, delete). Cache entries expire based on TTL.

This means:
- After updating a character, the old data may be served from cache for up to 5 minutes (default TTL)
- This is a known limitation and is planned for future enhancement

### Cache Configuration in AppState

The cache is initialized in `AppState::build_state()`:

```rust
let cache = Arc::new(MokaCache::with_default_ttl(config.cache.max_capacity));
```

The cache TTL is configured via `config.cache_ttl()` which returns `Duration::from_secs(config.cache.ttl_seconds)`.

## Cache Monitoring

### Moka Cache Metrics

Moka provides built-in metrics that can be accessed for monitoring:

```rust
// Future enhancement: expose cache hit/miss rates
let cache = MokaCache::new(max_capacity, ttl);
// cache.cache().hits()  // Cache hits
// cache.cache().misses()  // Cache misses
```

### Key Metrics to Monitor

| Metric | Description | Alert Threshold |
|--------|-------------|-----------------|
| Cache hit rate | Percentage of requests served from cache | < 80% |
| Cache miss rate | Percentage of requests requiring DB query | > 20% |
| Cache size | Number of entries in cache | > 90% of max_capacity |
| Eviction rate | Number of entries evicted per second | High rates indicate TTL too short |

## Cache Tuning

### Development

```toml
[cache]
type = "moka"
ttl_seconds = 300
max_capacity = 10000
```

### Production

```toml
[cache]
type = "moka"
ttl_seconds = 300
max_capacity = 10000
```

## Future Enhancements

1. **Cache invalidation on write**: Evict cache entries when data is modified
2. **Cache warming**: Pre-populate cache on startup
3. **Cache metrics**: Expose hit/miss rates via Prometheus
4. **Cache fallback**: Serve stale data when database is unavailable
