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

A Moka cache is constructed in `AppState` (capacity from `MARVEL_CACHE__MAX_CAPACITY`), but **no service reads or writes it yet**, so every request goes to PostgreSQL. `MARVEL_CACHE__TYPE` and `MARVEL_CACHE__TTL_SECONDS` are not applied. Database tuning (pool size, indexes) is what matters for scale today. See [Caching](../architecture/caching.md).

## Rate Limiting

The limiter is fixed in code at **60 requests per minute + 10 burst per client IP**, in memory, per API instance. The `MARVEL_RATE_LIMIT__*` variables are not applied yet.

### Tuning

- With N instances behind a load balancer, a client can make up to N × 70 requests per minute
- Behind a reverse proxy, all clients may appear as the proxy's IP and share one budget; rate-limit at the proxy (nginx `limit_req`) instead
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

## TLS

The API does not implement ACME; the `MARVEL_ACME__*` settings are not applied. Terminate TLS at a reverse proxy or load balancer (nginx, HAProxy, Caddy, a cloud load balancer) and forward plain HTTP to `marvel-api` on port 8080.

## Load Balancing

For multi-instance deployments:

1. **PQC signing keys (required)**: Set the same `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` and `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` on every instance. Without them, each instance generates its own key pair at startup and rejects tokens issued by the others, so users are randomly logged out
2. **Database**: Use a managed PostgreSQL with read replicas
3. **Migrations**: Run `marvel-api migrate --force` once per release, not from every instance at the same moment
4. **Rate Limiting**: Per-instance today; use the load balancer for a global limit
5. **Sessions**: No server-side sessions (PQC tokens); revocations are shared through the `revoked_tokens` table
6. **File Storage**: No local file storage (all data in database)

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
