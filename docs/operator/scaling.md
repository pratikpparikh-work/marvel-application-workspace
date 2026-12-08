# Scaling Guide

This guide covers performance tuning and scaling the Marvel Character Manager.

## Server Workers

### Configuration

```bash
MARVEL_SERVER__WORKERS=8
```

### Defaults

| Environment | Workers |
|-------------|---------|
| Default | 4 |
| Development | 8 |
| Production | 8 |

### Tuning

- Set workers to match the number of CPU cores
- For high-traffic deployments, set to `2 * CPU cores` (for I/O-bound workloads)
- Monitor CPU usage to find the optimal value

## Database Connection Pool

### Configuration

```bash
MARVEL_DATABASE__POOL_SIZE=20
```

### Defaults

| Environment | Pool Size |
|-------------|-----------|
| Default | 10 |
| Development | 20 |
| Production | 20 |

### Tuning

- Each worker can use up to 2 connections from the pool
- For N workers, set pool size to at least `N * 2`
- Monitor database connection usage:
  ```sql
  SELECT count(*) FROM pg_stat_activity WHERE datname = 'marvel';
  ```

## Cache Configuration

### Moka Cache (Default)

In-memory cache using the Moka library.

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_CACHE__TYPE` | `moka` | Cache type |
| `MARVEL_CACHE__TTL_SECONDS` | `300` | Cache entry TTL (5 minutes) |
| `MARVEL_CACHE__MAX_CAPACITY` | `10000` | Maximum cache entries |

### Cache Tuning

- **TTL**: Lower TTL for frequently changing data, higher TTL for static data
- **Max Capacity**: Set based on available memory and data size
- **DashMap**: Use for offline/single-instance deployments; Moka is the default

### Cache Keys

Cache keys follow the pattern: `{entity-type}:{id}` (e.g., `character:550e8400-e29b-41d4-a716-446655440000`)

### Cache Invalidation

> **Note**: The current implementation does not invalidate cache entries on update. Cache entries expire based on TTL. This may cause brief data staleness after updates.

## Rate Limiting

### Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE` | `60` (dev) / `120` (prod) | Requests per minute per IP |
| `MARVEL_RATE_LIMIT__BURST` | `10` | Burst capacity |

### Tuning

- Increase for high-traffic APIs
- Use a reverse proxy (nginx) for distributed rate limiting
- Monitor 429 responses to detect abuse

## PQC Token Configuration

### Token Expiry

```bash
# Access token expiry (default: 3600 seconds = 1 hour)
MARVEL_AUTH__JWT_EXPIRY_SECONDS=3600

# Refresh token expiry (default: 604800 seconds = 7 days)
MARVEL_AUTH__REFRESH_TOKEN_EXPIRY_SECONDS=604800
```

### PQC Algorithm Selection

```bash
# Signing algorithm: ml-dsa (default) or slh-dsa
MARVEL_AUTH__PQC_ALGORITHM=ml-dsa

# Enable ML-KEM-768 key encapsulation (optional, adds overhead)
MARVEL_AUTH__PQC_USE_KEM=false
```

### Tuning

- Shorter access token expiry improves security
- Longer refresh token expiry improves user experience
- Balance based on your security requirements

## Argon2 Configuration

### Password Hashing Parameters

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_AUTH__ARGON2_MEMORY_COST` | `65536` | Memory cost (64 MB) |
| `MARVEL_AUTH__ARGON2_TIME_COST` | `3` | Time cost (iterations) |
| `MARVEL_AUTH__ARGON2_PARALLELISM` | `4` | Parallelism (threads) |

### Tuning

- **Memory cost**: Higher = more secure but slower. 64 MB is a good balance.
- **Time cost**: Higher = more secure but slower. 3 iterations is standard.
- **Parallelism**: Set to the number of CPU cores available for hashing.

> **Warning**: Changing Argon2 parameters affects only new password hashes. Existing hashes remain valid.

## ACME/TLS Configuration

### Production TLS

```bash
MARVEL_ACME__ENABLED=true
MARVEL_ACME__DOMAINS=api.marvel-app.example.com
MARVEL_ACME__CACHE_DIR=/var/lib/marvel-api/acme-cache
```

### Tuning

- Use a dedicated ACME cache directory for persistence
- Ensure the domain resolves to the server's IP
- Port 80 and 443 must be accessible for ACME challenges

## Load Balancing

For multi-instance deployments:

1. **Database**: Use a managed PostgreSQL with read replicas
2. **Cache**: Use a shared cache solution or accept per-instance Moka caches
3. **Rate Limiting**: Move to a distributed rate limiter (e.g., Redis-based)
4. **Session**: No server-side sessions needed (stateless PQC tokens)
5. **File Storage**: No local file storage (all data in database)

### Example Architecture

```
Load Balancer (nginx/HAProxy)
├── marvel-api instance 1 (port 8080)
├── marvel-api instance 2 (port 8080)
└── marvel-api instance 3 (port 8080)

Shared resources:
├── PostgreSQL (managed or clustered)

## Monitoring Scaling

### Key Metrics to Watch

| Metric | Tool | Alert Threshold |
|--------|------|-----------------|
| CPU usage | `top`, `htop` | > 80% sustained |
| Memory usage | `top`, `htop` | > 80% |
| Database connections | `psql` query | > 80% of pool size |
| Response time | External monitoring | > 2s |
| Error rate | Log analysis | > 5% |
| Rate limited requests | HTTP 429 count | > 100/hour |

### Commands

```bash
# Monitor CPU and memory
top -p $(pgrep marvel-api)

# Monitor database connections
watch "psql -c 'SELECT count(*) FROM pg_stat_activity WHERE datname = '\''marvel'\'';'"

# Monitor API response time
curl -w "@curl-format.txt" -o /dev/null -s http://localhost:8080/api/v1/health

# Count rate limited requests
journalctl -u marvel-api | grep "429" | wc -l
```
