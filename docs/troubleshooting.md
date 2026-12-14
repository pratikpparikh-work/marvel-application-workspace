# Troubleshooting

Common issues and solutions for the Marvel Character Manager.

## Table of Contents

- [Database Connection Failures](#database-connection-failures)
- [PQC Token Configuration](#pqc-token-configuration)
- [Logged Out After the API Restarts (HTTP 401)](#logged-out-after-the-api-restarts-http-401)
- [Migration Errors](#migration-errors)
- [Rate Limit Issues (HTTP 429)](#rate-limit-issues-http-429)
- [CORS Errors](#cors-errors)
- [Frontend Can't Connect to API](#frontend-cant-connect-to-api)
- [Desktop App CSS Not Loading](#desktop-app-css-not-loading)
- [No Way to Create a Character](#no-way-to-create-a-character)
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
   - Start PostgreSQL: `just db-up` (database only) or `just docker-up` (full stack)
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
No PQC signing keys configured, generating new ML-DSA-44 key pair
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

Auto-generated keys are sufficient for development. For production, provide persistent keys to avoid token invalidation on restart. With more than one API instance, persistent keys are **required**: each instance would otherwise sign with its own key and reject tokens issued by the others.

---

## Logged Out After the API Restarts (HTTP 401)

### Symptom

- Every request returns 401 after `just dev-api` restarts or the `api` container is recreated
- The UI suddenly shows the login page
- The API log shows `rejected bearer token` warnings with the verification error

### Cause

Without configured PQC signing keys, the API generates a new key pair at every start. Tokens signed by the previous key no longer verify.

### Solution

- Development: log in again.
- Production: set `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` and `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` (see above).
- A 401 for a single token after logout is expected: logout stores the token's hash in the `revoked_tokens` table.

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
   - Local: `just migrate`
   - Docker Compose: the `api` container runs `marvel-api migrate --force` on every start. Restart it with `docker-compose -f installer/docker/docker-compose.yml restart api`.
   - Systemd: run `marvel-api migrate --force`, then restart the service.

2. **New migration file isn't picked up**
   - Migrations are compiled into `marvel-api`. Rebuild (`cargo build -p marvel-api`), or rebuild the image (`docker-compose ... up -d --build api`).

3. **API container exits right after starting**
   - A migration failed. Check `docker-compose -f installer/docker/docker-compose.yml logs api`.

4. **Migration already applied (conflict)**
   - Check status: `just migrate-status`
   - Migrations only run forward; add a new migration to undo a change

5. **Database out of sync**
   - Reset: `just migrate-reset` (drops and recreates all tables)

### Debug

```bash
# Check migration status
just migrate-status

# See what the database recorded
psql -U marvel -d marvel -c "SELECT migration, batch FROM migrations ORDER BY migration;"
```

---

## Rate Limit Issues (HTTP 429)

### Symptom

```
HTTP 429: Rate limit exceeded
```

### Cause

The per-IP rate limiter has exceeded its quota: 60 requests per minute + 10 burst, per client IP, in a fixed one-minute window.

### Solutions

1. **Limits are currently fixed in code**:
   - `crates/marvel-api/src/middleware/rate_limit.rs` uses 60 + 10. The `MARVEL_RATE_LIMIT__*` settings are loaded but not yet applied, so changing them has no effect.

2. **Check for runaway clients**:
   - The rate limiter keys on the request's client IP as the framework reports it
   - Behind a reverse proxy, every client may share the proxy's IP. Rate-limit at the proxy instead.

3. **Production tuning**:
   - See [Scaling Guide](operator/scaling.md) for rate limit tuning

---

## CORS Errors

### Symptom

```
Access to fetch at 'http://localhost:8080/api/v1/...' from origin 'http://localhost:3000' has been blocked by CORS policy
```

### Cause

The frontend is making requests to a different origin than the API server.

### Solutions

1. **Check the API's CORS headers**:
   - This repository has no CORS middleware of its own; cross-origin behaviour comes from the Laravel-Rust framework's defaults
   - Test with the `curl` command at the end of this guide and look for `access-control-allow-origin`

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
   - The providers must wrap the `Router` component, not be siblings. `app.rs` nests them like this:
     ```rust
     rsx! {
         AppStylesheet {}
         UIStoreProvider {
             AuthStoreProvider {
                 ToastProvider {
                     LibraryProvider {
                         Router::<Route> {}
                         ToastViewport {}
                     }
                 }
             }
         }
     }
     ```
   - Provider state must be created with `util::use_root_signal` (a signal owned by the root scope), not `use_signal`. A plain `use_signal` in a provider can be dropped when the route changes, which shows up as a sudden logout or "UNAUTHORIZED" with correct credentials.

2. **Wrong API URL**:
   - Set `MARVEL_API_URL` environment variable
   - Default: `http://localhost:8080`
   - For Docker Compose: `http://localhost:8080` (from host browser)
   - Note: This is a **compile-time** variable (`std::option_env!`), not runtime

3. **API server not running**:
   - Start the API: `just dev-api`
   - Check health: `curl http://localhost:8080/api/v1/health`

4. **CORS**:
   - See [CORS Errors](#cors-errors)
   - Test with: `curl -D - -H "Origin: http://localhost:3000" http://localhost:8080/api/v1/health`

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
   - The `document::Link` component in `app.rs` uses `asset!("/assets/css/main.css")`; assets are bundled by the Dioxus CLI
   - The `asset` feature must be enabled on the `dioxus` dependency

2. **App started with `cargo run`**:
   - `cargo run -p marvel-app` doesn't run the asset bundler, so the window opens unstyled
   - Start it with `just dev-app` (`dx serve --platform desktop -p marvel-app`)

3. **Rebuild after CSS changes**:
   - CSS is bundled by `dx` via `manganis`
   - After changing CSS files, let `dx serve` rebuild, or restart it

---

## No Way to Create a Character

### Symptom

There is no "new character" action in the UI, and `POST /api/v1/characters` returns 404 or 405.

### Cause

The API has no create route for characters. Characters are added through SuperheroAPI sync: in the UI, open search (⌘K) and choose **Search the Superhero API**; or use `GET /api/v1/sync/search`, `GET /api/v1/sync/id/{id}`, or the CLI. Editing and deleting work. (`ApiClient::create_character` exists in the frontend but nothing calls it.)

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

This is caused by the `dioxus` workspace dependency including the `server` feature, which enables `tokio` with `mio`. The fix is documented in [Build Guide](developer/build.md).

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

1. The repository adds no CORS middleware; responses carry whatever the Laravel-Rust framework sends by default. If a browser origin is blocked, add CORS handling in `crates/marvel-api/src/bootstrap.rs` (`with_middleware`), allowing the `Content-Type` and `Authorization` headers.

2. Check API logs for CORS errors:
   ```bash
   docker-compose -f installer/docker/docker-compose.yml logs api
   ```

3. Test CORS headers:
   ```bash
   curl -D - -o /dev/null -X POST http://localhost:8080/api/v1/auth/register \
     -H "Origin: http://localhost:3000" \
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
