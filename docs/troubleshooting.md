# Troubleshooting

Common issues and solutions for the Marvel Character Manager.

## Table of Contents

- [Database Connection Failures](#database-connection-failures)
- [JWT Secret Warnings](#jwt-secret-warnings)
- [Migration Errors](#migration-errors)
- [Rate Limit Issues (HTTP 429)](#rate-limit-issues-http-429)
- [CORS Errors](#cors-errors)
- [Frontend Can't Connect to API](#frontend-cant-connect-to-api)
- [Desktop App CSS Not Loading](#desktop-app-css-not-loading)
- [Password Validation Errors](#password-validation-errors)
- [Character Not Found Errors](#character-not-found-errors)
- [Permission Denied Errors](#permission-denied-errors)
- [Docker Issues](#docker-issues)

---

## Database Connection Failures

### Symptom

```
Database health check failed
```

or

```
error: connection refused to server
```

### Causes & Solutions

1. **PostgreSQL not running**
   - Start PostgreSQL: `just docker-up`
   - Or start manually: `pg_ctl -D /usr/local/var/postgres start`

2. **Wrong database URL**
   - Check `MARVEL_DATABASE__URL` in `.env` or environment
   - For Docker Compose: use `postgres://marvel:marvel@postgres/marvel` (hostname `postgres` matches service name)
   - Default: `postgres://marvel:marvel@localhost/marvel`

3. **Database doesn't exist**
   - Create the database: `createdb -U marvel marvel`
   - Or use Docker: `docker exec -it postgres psql -U marvel -c "CREATE DATABASE marvel;"`

4. **Authentication failed**
   - Ensure PostgreSQL user `marvel` with password `marvel` exists
   - Check `pg_hba.conf` for authentication settings

5. **Connection pool exhausted**
   - Increase `MARVEL_DATABASE__POOL_SIZE` (default: 10, dev/prod: 20)
   - Check for long-running queries or connection leaks

### Debug

```bash
# Test database connectivity
psql -h localhost -U marvel -d marvel -c "SELECT 1;"

# Check PostgreSQL logs
docker logs marvel-postgres
```

---

## PQC Token Configuration

### Symptom

```
PQC signing keys not configured — auto-generating ephemeral keys
```

### Cause

No PQC signing keys were found in the configuration. The server auto-generates keys at startup, but these are ephemeral (lost on restart).

### Solution

Configure PQC signing keys via environment variables:

```bash
# Set the PQC algorithm
MARVEL_AUTH__PQC_ALGORITHM=ml-dsa

# Optionally provide PEM-encoded keys
# MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----...
# MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY=-----BEGIN PUBLIC KEY-----...
# MARVEL_AUTH__PQC_KEM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----...
# MARVEL_AUTH__PQC_KEM_PUBLIC_KEY=-----BEGIN PUBLIC KEY-----...
```

### Note

Auto-generated keys are sufficient for development. For production, provide persistent keys to avoid token invalidation on restart.

---

## Migration Errors

### Symptom

```
error: no migration found
```

or

```
error: column "x" does not exist
```

### Causes & Solutions

1. **Migrations not applied**
   - Run: `just migrate`
   - Or manually: `sqlx migrate run`

2. **Migration files missing**
   - Ensure `migrations/` directory exists and contains `.sql` files
   - The migrations directory is mounted in Docker Compose at `../../migrations:/docker-entrypoint-initdb.d`

3. **Migration already applied (conflict)**
   - Check status: `just migrate-status`
   - Migrations only run forward; add a new migration to undo a change

4. **Database out of sync**
   - Reset: `just migrate-reset` (drops and recreates all tables)

### Debug

```bash
# Check migration status
sqlx migrate info

# Run migrations with verbose output
MARVEL_ENV=development sqlx migrate run --source migrations -v
```

---

## Rate Limit Issues (HTTP 429)

### Symptom

```
HTTP 429: Rate limit exceeded
```

### Cause

The per-IP rate limiter has exceeded its quota. Default: 60 requests per minute + 10 burst.

### Solutions

1. **Increase rate limits** (environment variables):

   ```bash
   MARVEL_RATE_LIMIT__REQUESTS_PER_MINUTE=120
   MARVEL_RATE_LIMIT__BURST=20
   ```

2. **Check for runaway clients**:
   - The rate limiter uses `X-Forwarded-For` header or falls back to `"unknown"`
   - Behind a proxy, ensure `X-Forwarded-For` is set correctly

3. **Production tuning**:
   - See [Scaling Guide](operator/scaling.md) for rate limit tuning

---

## CORS Errors

### Symptom

```
Access to fetch at 'http://localhost:8080/api/v1/...' from origin 'http://localhost:8081' has been blocked by CORS policy
```

### Cause

The frontend is making requests to a different origin than the API server.

### Solutions

1. **Ensure API server allows CORS**:
   - The Salvo server should have CORS middleware configured
   - Check `crates/marvel-api/src/app.rs` for CORS configuration

2. **Use same origin**:
   - Run both on the same port (e.g., via proxy)
   - Or configure the frontend to use the correct API URL

3. **Set correct API URL**:
   ```bash
   MARVEL_API_URL=http://localhost:8080
   ```

---

## Frontend Can't Connect to API

### Symptom

- Frontend shows "Error Loading Characters" or empty lists
- Network tab shows failed requests to API
- Login/register returns "Login failed: UNAUTHORIZED" even with correct credentials

### Causes & Solutions

1. **Context not provided to Router children**:
   - The `AuthStoreProvider`, `UIStoreProvider`, and `ToastProvider` must wrap the `Router` component, not be siblings
   - Fix: Ensure providers are nested in `app.rs`:
     ```rust
     rsx! {
         AuthStoreProvider {
             UIStoreProvider {
                 ToastProvider {
                     Header {}
                     Router::<Route> {}
                     Footer {}
                 }
             }
         }
     }
     ```

2. **Wrong API URL**:
   - Set `MARVEL_API_URL` environment variable
   - Default: `http://localhost:8080`
   - For Docker Compose: `http://localhost:8080` (from host browser)
   - Note: This is a **compile-time** variable (`std::option_env!`), not runtime

3. **API server not running**:
   - Start the API: `just dev-api`
   - Check health: `curl http://localhost:8080/api/v1/health`

4. **CORS not configured**:
   - Ensure CORS middleware is added to the API router
   - Check `crates/marvel-api/src/app.rs` for CORS configuration
   - Test with: `curl -D - http://localhost:8080/api/v1/health`

5. **Desktop app CSS 404**:
   - Ensure `document::Link` in `app.rs` uses `asset!()` for CSS inclusion
   - Do NOT use `with_custom_head` in `main.rs` for desktop — it causes 404s
   - The `document::Link` component handles CSS for both web and desktop targets

---

## Desktop App CSS Not Loading

### Symptom

- Desktop app opens but styles are missing (unstyled HTML)

### Causes & Solutions

1. **CSS not bundled**:
   - Ensure `assets/css/main.css` exists
   - The `document::Link` component in `app.rs` uses `asset!("/assets/css/main.css")` to bundle CSS at compile time
   - The `asset` feature must be enabled on the `dioxus` dependency

2. **Desktop CSS not injected**:
   - For desktop builds, `main.rs` uses `with_custom_head` to inject the CSS link
   - Ensure the `desktop` feature is enabled: `cargo run -p marvel-app --no-default-features --features desktop`

3. **Rebuild after CSS changes**:
   - CSS is bundled at compile time by `manganis`
   - After changing CSS files, rebuild the app

---

## Password Validation Errors

### Symptom

```
Password must be at least 8 characters
```

or

```
Password must be at most 128 characters
```

### Cause

Password does not meet validation requirements.

### Requirements

| Rule | Constraint |
|------|-----------|
| Minimum length | 8 characters |
| Maximum length | 128 characters |
| Uppercase letter | At least 1 (A-Z) |
| Lowercase letter | At least 1 (a-z) |
| Digit | At least 1 (0-9) |

### Solution

Ensure passwords meet these requirements before submitting the registration form.

---

## Character Not Found Errors

### Symptom

```
HTTP 404: NOT_FOUND: character not found
```

### Causes & Solutions

1. **Invalid ID format**:
   - Character IDs are UUIDs
   - Ensure the ID is a valid UUID string

2. **Character was deleted**:
   - If a character was deleted, all related data (appearances, character_powers) are cascade-deleted

3. **Database not migrated**:
   - Run `just migrate` to ensure all tables exist

---

## Permission Denied Errors

### Symptom

```
HTTP 403: FORBIDDEN: ...
```

### Cause

The authenticated user does not have sufficient permissions.

### Solution

- Check your user's role: `admin`, `moderator`, or `user`
- Admin and moderator roles have elevated permissions
- Contact an admin to change your role if needed

---

### Symptom

```
error: This wasm target is unsupported by mio (only the WASI and Emscripten wasm targets are supported). If using Tokio, disable the net feature.
```

### Cause

The `dioxus` workspace dependency includes the `server` feature, which enables `tokio` with networking features (`mio`). The `mio` crate does not support `wasm32-unknown-unknown` targets.

### Solution

The workspace `Cargo.toml` has been updated to remove the `server` feature from the `dioxus` dependency (only `logger` and `hooks` are enabled). Additionally, `marvel-app/Cargo.toml` uses target-specific `reqwest` dependencies:

```toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
reqwest = { version = "0.13", default-features = false, features = ["json"] }

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
reqwest.workspace = true
```

This ensures `reqwest` doesn't pull in `rustls`/`tokio` on WASM targets.

---

## Docker Issues

### Symptom

```
ERROR: failed to build: failed to solve: failed to prepare ... failed to create snapshot: missing parent ... bucket: not found
```

### Cause

Docker Desktop's build cache is corrupted.

### Solution

```bash
# Clean all Docker data
docker system prune -a -f

# Rebuild with no cache
docker buildx build --no-cache -f installer/docker/Dockerfile -t marvel-api .
docker buildx build --no-cache -f installer/docker/Dockerfile.frontend -t marvel-app .
```

### WASM Build Failure

If the frontend Docker build fails with:
```
error: This wasm target is unsupported by mio
```

This is caused by the `dioxus` workspace dependency including the `server` feature, which enables `tokio` with `mio`. The fix is documented in [Build Guide](../developer/build.md).

### Symptom

```
Error response from daemon: port is already allocated
```

### Solution

```bash
# Check what's using the port
lsof -i :8080

# Stop existing containers
just docker-down

# Or kill the process
kill $(lsof -t -i :8080)
```

### Symptom

```
permission denied while trying to connect to the Docker daemon socket
```

### Solution

```bash
sudo usermod -aG docker $USER
# Log out and back in
```

### Symptom

Frontend shows "Error Loading Characters" or empty lists, but API works via curl

### Cause

CORS headers not configured on the API server, or CORS configuration is invalid.

### Solution

1. Verify CORS is configured in `crates/marvel-api/src/app.rs`:
   - `allow_origin(Any)` or specific origins
   - `allow_headers(vec!["Content-Type", "Authorization"])`
   - Do NOT use `allow_credentials(true)` with `allow_origin(Any)` — this is invalid

2. Check API logs for CORS errors:
   ```bash
   docker-compose -f installer/docker/docker-compose.yml logs api
   ```

3. Test CORS headers:
   ```bash
   curl -D - -o /dev/null -X POST http://localhost:8080/api/v1/auth/register \
     -H "Origin: http://localhost:8081" \
     -H "Content-Type: application/json" \
     -d '{"email":"test@test.com","password":"TestPass123"}'
   ```
   Should include `access-control-allow-origin: *` in the response headers.

### Symptom

Docker image build fails with `openssl` errors

### Solution

The Dockerfile installs `pkg-config` and `libssl-dev` which are required for building Rust crypto crates. Ensure these are available:

```bash
# On Ubuntu/Debian
apt-get update && apt-get install -y pkg-config libssl-dev
```
