# Deployment Guide

This guide covers deploying the Marvel Character Manager in production.

## Deployment Options

| Method | Use Case |
|--------|----------|
| Docker Compose | Quick deployment, development, staging |
| Systemd | Production on bare metal or VM |
| Manual Binary | Custom deployment, embedded systems |

## Docker Compose Deployment

### Prerequisites

- Docker 20.10+
- Docker Compose (or Docker with Compose plugin)

### Steps

1. **Clone the repository**:

   ```bash
   git clone <repository-url>
   cd 3-layer-application
   ```

2. **Start services**:

   ```bash
   just docker-up
   ```

   This starts three containers:
   - `postgres` — PostgreSQL 16 (port 5432)
   - `api` — Marvel API server (port 8080)
   - `frontend` — Nginx serving the WASM frontend (port 8081)

   The `api` container waits for PostgreSQL to be healthy, runs `marvel-api migrate --force`, then starts serving. No separate migration step is needed. If it exits, check `docker-compose -f installer/docker/docker-compose.yml logs api`.

3. **Rebuild after code or migration changes**:

   ```bash
   docker-compose -f installer/docker/docker-compose.yml up -d --build
   ```

4. **Verify**:

   ```bash
   curl http://localhost:8080/api/v1/health
   curl http://localhost:8081
   ```

### Configuration

Environment variables are set in `installer/docker/docker-compose.yml`:

```yaml
environment:
  DATABASE_URL: postgres://marvel:marvel@postgres/marvel
  MARVEL_DATABASE__URL: postgres://marvel:marvel@postgres/marvel
  MARVEL_AUTH__PQC_ALGORITHM: ml-dsa
  MARVEL_ENV: development
```

For production, override these with secure values:

```bash
# Configure PQC algorithm (ml-dsa or slh-dsa)
MARVEL_AUTH__PQC_ALGORITHM=ml-dsa

# Optionally provide persistent PQC keys
# MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----...
# MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY=-----BEGIN PUBLIC KEY-----...

# Use production environment
MARVEL_ENV=production
```

### Stopping Services

```bash
just docker-down
```

## Systemd Deployment

### Prerequisites

  - Rust 1.100.1+ (for building)
- PostgreSQL 16 (installed and running)
- Root access

### Steps

1. **Build release binary**:

   ```bash
   just release
   ```

2. **Run the install script**:

   ```bash
   sudo ./installer/install.sh
   ```

   This script:
   - Copies `marvel-api` to `/usr/local/bin/`
   - Creates `/opt/marvel/config/` directory
   - Copies config files
   - Installs the systemd service file

3. **Configure environment**:

   Edit `/opt/marvel/config/default.toml` or set environment variables in the systemd service file:

   ```bash
   sudo systemctl edit marvel-api
   ```

   Add:
   ```
   [Service]
   Environment=MARVEL_ENV=production
   Environment=MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel
   Environment=MARVEL_AUTH__PQC_ALGORITHM=ml-dsa
   ```

4. **Start the service**:

   ```bash
   sudo systemctl daemon-reload
   sudo systemctl start marvel-api
   ```

5. **Enable auto-start on boot**:

   ```bash
   sudo systemctl enable marvel-api
   ```

6. **Verify**:

   ```bash
   sudo systemctl status marvel-api
   curl http://localhost:8080/api/v1/health
   ```

### Service File

The service file is at `/etc/systemd/system/marvel-api.service`:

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

### Managing the Service

```bash
sudo systemctl start marvel-api      # Start
sudo systemctl stop marvel-api       # Stop
sudo systemctl restart marvel-api    # Restart
sudo systemctl status marvel-api     # Check status
sudo journalctl -u marvel-api -f     # View logs (live)
```

## Manual Binary Deployment

### Steps

1. **Build release binary**:

   ```bash
   cargo build --release -p marvel-api
   ```

2. **Copy to target server**:

   ```bash
   scp target/release/marvel-api user@server:/usr/local/bin/
   ```

3. **Set up configuration**:

   ```bash
   mkdir -p /opt/marvel/config
   cp config/default.toml /opt/marvel/config/
   cp config/production.toml /opt/marvel/config/
   ```

4. **Set environment variables**:

   ```bash
   export MARVEL_ENV=production
   export MARVEL_CONFIG_DIR=/opt/marvel/config
   export MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel
    export MARVEL_AUTH__PQC_ALGORITHM=ml-dsa
   ```

5. **Run the binary**:

   ```bash
   /usr/local/bin/marvel-api
   ```

## Frontend Deployment

### Docker (Recommended)

The frontend is built as a WASM bundle and served by nginx. See the Docker Compose deployment above.

### Manual Web Build

```bash
rustup target add wasm32-unknown-unknown
cargo binstall dioxus-cli@0.8.0-alpha.4

# MARVEL_API_URL is compiled in; set it to the public API address
MARVEL_API_URL=https://api.example.com dx bundle -p marvel-app --platform web --out-dir dist
```

Serve `dist/public/` with any static file server (nginx, Apache, etc.).

### Desktop App

```bash
MARVEL_API_URL=https://api.example.com dx bundle -p marvel-app --platform desktop --release
```

## Database Setup for Production

### PostgreSQL Configuration

For production, use a managed PostgreSQL service (AWS RDS, Google Cloud SQL, etc.) or configure your own:

```bash
# Create database and user
createdb -O marvel marvel
```

### Running Migrations

```bash
# Set environment
export MARVEL_ENV=production
export MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel

# Run migrations (embedded in the binary; --force skips the production confirmation)
marvel-api migrate --force
# or, from a source checkout
just migrate
```

## Health Check

```bash
curl http://localhost:8080/api/v1/health
```

Expected response:

```json
{"status":"ok","version":"0.1.0"}
```

## Next Steps

- [Configuration Guide](configuration.md)
- [Operations Guide](operations.md)
- [Migration Guide](migrations.md)
