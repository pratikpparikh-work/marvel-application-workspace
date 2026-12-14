# ADR-0006: Deployment Strategy

## Status

Accepted. Amended 2026-12 (see below).

## Amendment (2026-12): migrations run from the API container

After the move to Laravel-Rust ([ADR-0009](0009-use-laravel-rust.md)), the Compose setup changed:

- PostgreSQL no longer mounts `migrations/` into `/docker-entrypoint-initdb.d`.
- The `api` service runs `marvel-api migrate --force && exec marvel-api`, so pending migrations apply on every container start.
- A `frontend` service (nginx serving the `dx bundle` output) runs on port 8081.
- Systemd deployments must run `marvel-api migrate --force` themselves before restarting.

The current file is `installer/docker/docker-compose.yml`. The snippets below show the original decision.

## Context

The application needs to support multiple deployment strategies for different environments:
- **Development**: Quick local setup with minimal configuration
- **Production**: Scalable, secure deployment with TLS, monitoring, and backup
- **Testing**: Isolated test database with automatic migration rollback
- **Docker**: Containerized deployment for orchestration platforms

## Decision

We will support multiple deployment strategies:

### 1. Docker Compose (Recommended for Development & Small Production)

A `docker-compose.yml` file orchestrates PostgreSQL and the application:

```yaml
services:
  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_DB: marvel
      POSTGRES_USER: marvel
      POSTGRES_PASSWORD: marvel
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./migrations:/docker-entrypoint-initdb.d/

  api:
    build: .
    depends_on:
      - postgres
    environment:
      DATABASE_URL: postgres://marvel:marvel@postgres/marvel
      MARVEL_ENV: production
    ports:
      - "8080:8080"

volumes:
  postgres_data:
```

### 2. Systemd Service (Production on Bare Metal)

A systemd unit file manages the API server:

```ini
[Unit]
Description=Marvel Character API
After=network.target

[Service]
Type=simple
User=marvel
WorkingDirectory=/opt/marvel
ExecStart=/opt/marvel/marvel-api
Restart=on-failure
EnvironmentFile=/opt/marvel/.env

[Install]
WantedBy=multi-user.target
```

### 3. Manual Binary Deployment

Pre-built release binaries can be deployed directly:

```bash
# Build release binary
cargo build --workspace --release

# Copy binaries
cp target/release/marvel-api /usr/local/bin/
cp target/release/marvel-cli /usr/local/bin/

# Configure environment
cp .env.example /opt/marvel/.env
# Edit .env with production values

# Run
marvel-api
```

### 4. CI/CD Pipeline

GitHub Actions builds and tests on every push:

```yaml
- cargo fmt --all --check
- cargo clippy --workspace -- -D warnings
- cargo test --workspace
- cargo build --workspace --release
```

## Consequences

- **Pros**:
  - Multiple deployment options for different use cases
  - Docker Compose for quick local development
  - Systemd for production reliability
  - Manual binary deployment for air-gapped environments
  - CI/CD pipeline ensures quality on every commit

- **Cons**:
  - Multiple deployment methods increase maintenance surface
  - Docker adds container overhead
  - Systemd requires Linux (not cross-platform)

## Alternatives Considered

- **Kubernetes**: Overkill for a single-application deployment
- **Serverless (AWS Lambda, etc.)**: Not suitable for long-running API with database connections
- **Fly.io / Render**: Good managed options but add vendor lock-in
