# Deployment Architecture

This document describes the deployment architecture for the Marvel Character Manager.

## Architecture Overview

```
                    ┌─────────────────────────┐
                    │       Users / Clients    │
                    │  (Browser, Desktop App)  │
                    └──────────┬──────────────┘
                               │
                    ┌──────────▼──────────────┐
                    │    Reverse Proxy / LB    │
                    │    (nginx, Traefik)      │
                    └──────────┬──────────────┘
                               │
              ┌────────────────┼────────────────┐
              │                │                │
    ┌─────────▼──┐  ┌─────────▼──┐  ┌─────────▼──┐
    │  marvel-api │  │  marvel-api │  │  marvel-api │
    │  (instance) │  │  (instance) │  │  (instance) │
    └─────────┬──┘  └─────────┬──┘  └─────────┬──┘
              │                │                │
              └────────────────┼────────────────┘
                               │
                    ┌──────────▼──────────────┐
                    │      PostgreSQL 16      │
                    │   (primary + replicas)  │
                     └─────────────────────────┘
                                │
                     ┌──────────▼──────────────┐
                     │    Moka Cache (in-mem)   │
                     │   (per-instance)         │
                     └─────────────────────────┘
```

## Single-Instance Deployment (Development)

```
┌─────────────────────────────────────────┐
│  Docker Desktop / Local Machine          │
│                                          │
│  ┌─────────────┐  ┌──────────────────┐  │
│  │  marvel-api │  │  marvel-app      │  │
│  │  (port 8080)│  │  (port 8081)     │  │
│  └──────┬──────┘  └──────────────────┘  │
│         │                                │
│  ┌──────▼──────┐                         │
│  │ PostgreSQL  │                         │
│  │  (port 5432)│                         │
│  └─────────────┘                         │
└─────────────────────────────────────────┘
```

## Docker Compose Deployment

### Services

The `installer/docker/docker-compose.yml` defines three services:

#### 1. PostgreSQL

```yaml
services:
  postgres:
    image: postgres:16
    environment:
      POSTGRES_USER: marvel
      POSTGRES_PASSWORD: marvel
      POSTGRES_DB: marvel
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U marvel"]
      interval: 5s
      timeout: 5s
      retries: 5
```

- **Image**: PostgreSQL 16
- **Port**: 5432
- **Health check**: `pg_isready -U marvel`
- **Migrations**: Not handled by PostgreSQL. The API container applies them (below).
- **Data volume**: `postgres_data`

#### 2. API Server

```yaml
  api:
    build:
      context: ../..
      dockerfile: installer/docker/Dockerfile
    command: ["sh", "-c", "marvel-api migrate --force && exec marvel-api"]
    ports:
      - "8080:8080"
    environment:
      DATABASE_URL: postgres://marvel:marvel@postgres/marvel
      MARVEL_DATABASE__URL: postgres://marvel:marvel@postgres/marvel
      MARVEL_AUTH__JWT_SECRET: <set a real secret>
      MARVEL_ENV: development
      SUPERHERO_API_TOKEN: <your SuperheroAPI token>
      APP_KEY: base64:<generated key>
      APP_URL: http://localhost:8080
      APP_HOST: 0.0.0.0
      APP_PORT: 8080
    depends_on:
      postgres:
        condition: service_healthy
```

- **Dockerfile**: `installer/docker/Dockerfile`
- **Port**: 8080
- **Depends on**: PostgreSQL (with health check)
- **Startup**: runs `marvel-api migrate --force` (pending migrations are applied on **every** start), then `exec marvel-api`. A failed migration stops the container.
- **Migrations are embedded** in the binary, so new migrations need `docker-compose up -d --build api`.
- **Environment**: Database URL, Laravel-Rust app settings (`APP_*`), SuperheroAPI token, environment

#### 3. Frontend

```yaml
  frontend:
    build:
      context: ../..
      dockerfile: installer/docker/Dockerfile.frontend
    ports:
      - "8081:80"
    environment:
      MARVEL_API_URL: http://api:8080
    depends_on:
      - api
```

- **Dockerfile**: `installer/docker/Dockerfile.frontend`
- **Port**: 8081 (maps to nginx port 80)
- **API URL**: compiled into the bundle at build time (default `http://localhost:8080`, which works when the browser runs on the Docker host). The `MARVEL_API_URL` runtime variable in the compose file has no effect.
- **Served by**: nginx:alpine

### Dockerfile (API)

```dockerfile
FROM rust:latest AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev
COPY . .
RUN cargo build --release -p marvel-api

FROM ubuntu:24.04
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/marvel-api /usr/local/bin/marvel-api
EXPOSE 8080
CMD ["marvel-api"]
```

**Multi-stage build**:
1. **Builder**: Rust latest with SSL dependencies, builds release binary
2. **Runtime**: Ubuntu 24.04 with only ca-certificates (small attack surface)

### Dockerfile (Frontend)

```dockerfile
FROM rust:latest AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev
RUN rustup target add wasm32-unknown-unknown
COPY . .
RUN cargo build -p marvel-app --target wasm32-unknown-unknown --release

FROM nginx:alpine
COPY --from=builder /app/target/wasm32-unknown-unknown/release/marvel-app.wasm /usr/share/nginx/html/
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
```

**Multi-stage build**:
1. **Builder**: Rust latest with WASM target, builds WASM bundle
2. **Runtime**: nginx:alpine serving static files

## Systemd Deployment

### Service File

Location: `/etc/systemd/system/marvel-api.service`

```ini
[Unit]
Description=Marvel Character Management API Server
After=network.target postgresql.service
Requires=postgresql.service

[Service]
Type=simple
User=marvel
Group=marvel
WorkingDirectory=/opt/marvel
ExecStart=/usr/local/bin/marvel-api
Restart=always
RestartSec=5
Environment=MARVEL_ENV=production
Environment=MARVEL_CONFIG_DIR=/opt/marvel/config
Environment=MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel

[Install]
WantedBy=multi-user.target
```

### Key Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `User` | `marvel` | Runs as non-root user |
| `Restart` | `always` | Auto-restart on crash |
| `RestartSec` | `5` | 5-second delay between restarts |
| `After` | `network.target postgresql.service` | Wait for network and database |
| `Requires` | `postgresql.service` | Require PostgreSQL to be running |

### Install Script

The `installer/install.sh` script:
1. Builds the release binary: `cargo build --release -p marvel-api`
2. Copies binary to `/usr/local/bin/`
3. Creates `/opt/marvel/config/` directory
4. Copies config files
5. Installs systemd service file
6. Reloads systemd daemon

### Frontend Deployment (Systemd)

The frontend is not deployed via systemd. It's either:
- Served via Docker (nginx container)
- Or built as WASM and served by a separate web server

## Networking

### Port Mapping

| Service | Docker Port | Systemd Port |
|---------|-------------|--------------|
| PostgreSQL | 5432 | (localhost only) |
| API Server | 8080 | 8080 |
| Frontend | 8081 | 8081 (or via reverse proxy) |

### Reverse Proxy (Production)

For production, use a reverse proxy (nginx, Traefik, Caddy) in front of the API:

```nginx
server {
    listen 443 ssl;
    server_name api.marvel-app.example.com;

    # TLS configuration
    ssl_certificate /etc/letsencrypt/live/api.marvel-app.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/api.marvel-app.example.com/privkey.pem;

    location / {
        proxy_pass http://localhost:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

### TLS

Terminate TLS at the reverse proxy above. The API does not implement ACME; the `MARVEL_ACME__*` settings in `config/production.toml` are loaded but not applied.

## Environment Variables for Production

| Variable | Example Value | Description |
|----------|---------------|-------------|
| `MARVEL_ENV` | `production` | Environment |
| `MARVEL_DATABASE__URL` | `postgres://marvel:marvel@db-host/marvel` | Database URL |
| `MARVEL_AUTH__PQC_ALGORITHM` | `ml-dsa` | PQC signing algorithm |
| `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` | PEM | Persistent signing key (required for restarts and multiple instances) |
| `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` | PEM | Matching public key |
| `SUPERHERO_API_TOKEN` | (secret) | SuperheroAPI token for sync |
| `APP_KEY` | `base64:…` | Laravel-Rust application key |
| `APP_URL` | `https://api.example.com` | Public API URL |
| `MARVEL_DATABASE__POOL_SIZE` | `20` | DB connection pool |
| `MARVEL_LOGGING__LEVEL` | `info` | Log level |
| `MARVEL_LOGGING__FORMAT` | `json` | Log format |

## Security Considerations

1. **Non-root user**: API runs as `marvel` user (not root)
2. **Minimal runtime image**: Ubuntu 24.04 with only ca-certificates
3. **TLS**: Terminate HTTPS at a reverse proxy (ACME is not implemented in the API)
4. **Secrets**: Never commit `.env`, real tokens or keys to version control, including `docker-compose.yml` and `.env.example`
5. **Database**: Use connection pooling, set appropriate timeouts
6. **Rate limiting**: Enabled by default to prevent abuse
