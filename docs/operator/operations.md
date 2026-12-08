# Operations Guide

This guide covers health checks, logging, monitoring, and rate limiting for the Marvel Character Manager.

## Health Checks

### API Health Check

```bash
curl http://localhost:8080/api/v1/health
```

**Response** `200 OK`:

```json
{"status":"ok","version":"0.1.0"}
```

### Database Health Check

The API server performs a database health check on startup:

```
INFO: Database connection established
```

If the database is unreachable:

```
ERROR: Database health check failed
```

The server exits with code 1 if the database health check fails.

### Docker Health Checks

The Docker Compose setup includes health checks for PostgreSQL:

```yaml
healthcheck:
  test: ["CMD-SHELL", "pg_isready -U marvel"]
  interval: 5s
  timeout: 5s
  retries: 5
```

## Logging

### Log Configuration

Logging is configured via environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_LOGGING__LEVEL` | `info` | Log level: `debug`, `info`, `warn`, `error` |
| `MARVEL_LOGGING__FORMAT` | `json` | Format: `json` or `pretty` |

### Log Levels

| Level | Description | Use Case |
|-------|-------------|----------|
| `debug` | Detailed diagnostic information | Development |
| `info` | General operational messages | Production default |
| `warn` | Warning messages | Production |
| `error` | Error messages | Always logged |

### Log Format

**JSON format** (production default):

```json
{"timestamp":"2024-01-01T00:00:00Z","level":"INFO","fields":{"message":"Starting marvel-api server on 0.0.0.0:8080"},"target":"marvel_api"}
```

**Pretty format** (development):

```
2024-01-01T00:00:00.000000Z  INFO marvel_api: Starting marvel-api server on 0.0.0.0:8080
```

### Log Output

Logs are written to **stderr** (standard error). This is the standard practice for containerized applications.

### Viewing Logs

```bash
# Systemd
sudo journalctl -u marvel-api -f

# Docker
docker logs -f <container-name>

# Direct stderr capture
cargo run -p marvel-api 2>&1 | tee server.log
```

## Monitoring

### Metrics

The application does not currently expose Prometheus metrics. This is planned for future releases.

### What to Monitor

| Metric | How to Check | Alert Threshold |
|--------|-------------|-----------------|
| API health | `curl http://localhost:8080/api/v1/health` | HTTP 200 |
| Database connectivity | Database health check on startup | Server exits if DB unreachable |
| Rate limiting | HTTP 429 responses | High 429 rate indicates abuse |
| Error rate | Log analysis (error level) | > 5% error rate |
| Response time | External monitoring | > 2s for API calls |

### Log-Based Monitoring

Search logs for error patterns:

```bash
# Systemd
sudo journalctl -u marvel-api | grep ERROR

# Docker
docker logs <container-name> 2>&1 | grep ERROR
```

## Rate Limiting

### Configuration

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE` | `60` (dev) / `120` (prod) | Requests per minute per IP |
| `MARVEL_RATE_LIMIT__BURST` | `10` | Burst capacity |

### How It Works

- Rate limiting is applied to all API endpoints
- Limits are tracked per IP address (using `X-Forwarded-For` header)
- The total limit is `requests_per_minute + burst`
- A rolling 60-second window is used

### Rate Limited Response

**HTTP 429 Too Many Requests**

```
Rate limit exceeded
```

The response includes an `X-RateLimit-Limit` header:

```
X-RateLimit-Limit: 70
```

### Tuning Rate Limits

For high-traffic deployments, increase the limits:

```bash
MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE=200
MARVEL_RATE_LIMIT__BURST=30
```

### Behind a Reverse Proxy

When running behind a reverse proxy (nginx, HAProxy, etc.), ensure:
1. The proxy sets the `X-Forwarded-For` header
2. Rate limiting is configured on the proxy as well (for distributed rate limiting)

## Graceful Shutdown

The API server handles `SIGTERM` and `SIGINT` signals for graceful shutdown:

1. Stop accepting new connections
2. Wait for in-flight requests to complete
3. Close database connections
4. Exit

```bash
# Graceful shutdown (systemd)
sudo systemctl stop marvel-api

# Graceful shutdown (manual)
kill -TERM <pid>
```

## Restart Policy

The systemd service is configured with automatic restart:

```ini
Restart=always
RestartSec=5
```

This means:
- The service automatically restarts on crash
- There is a 5-second delay between restart attempts
- The service restarts on system reboot (if enabled)

## Session Management

- Sessions are stateless (PQC token-based)
- No server-side session storage
- Token revocation is handled client-side (logout clears the token)
- No session cleanup is needed on the server

## Cache Management

The cache is in-memory (Moka) or DashMap-based:
- Cache entries expire automatically based on TTL
- No manual cache cleanup is needed
- Cache is ephemeral — restarting the server clears the cache
