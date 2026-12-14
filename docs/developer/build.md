# Building the Application

This guide covers building the Marvel Character Manager for development and production.

## Development Build

```bash
just build
# or
cargo build --workspace
```

This builds all crates in debug mode. Output binaries are in `target/debug/`.

## Release Build

```bash
just release
# or
cargo build --workspace --release
```

This builds all crates in release mode with:
- LTO (Link Time Optimization)
- Single codegen unit
- `panic = "abort"`

Output binaries are in `target/release/`.

## Building Individual Crates

```bash
# API server only
cargo build -p marvel-api

# Frontend only (web target)
cargo build -p marvel-app

# Frontend only (desktop target)
cargo build -p marvel-app --no-default-features --features desktop
```

## Frontend Builds

### Web (WASM)

```bash
# Install wasm target
rustup target add wasm32-unknown-unknown

# Build WASM bundle
cargo build -p marvel-app --target wasm32-unknown-unknown --release

# The WASM file will be at:
# target/wasm32-unknown-unknown/release/marvel-app.wasm
```

> **Note**: The `marvel-app` crate uses target-specific dependencies for `reqwest`. On `wasm32` targets, `reqwest` is built with `default-features = false` (no TLS — uses the browser's built-in HTTPS). On native targets, it uses the workspace default with `rustls`. Additionally, the `dioxus` workspace dependency no longer enables the `server` feature (which pulls in `tokio`/`mio` that are incompatible with `wasm32`).

For a deployable web bundle (HTML, JS glue, WASM and hashed CSS), use the Dioxus CLI as the frontend Dockerfile does:

```bash
dx bundle -p marvel-app --platform web --out-dir dist
# static files are in dist/public/
```

`MARVEL_API_URL` is compiled in. Set it in the environment of this command if the API isn't at `http://localhost:8080`.

### Desktop

```bash
# Run during development
dx serve --platform desktop -p marvel-app

# Produce a desktop bundle
dx bundle -p marvel-app --platform desktop --release
```

Use `dx`, not `cargo run`: `cargo run` skips asset bundling and the window opens without styles.

## Docker Builds

### API Server

```bash
just docker-build
# or
docker build -f installer/docker/Dockerfile -t marvel-api .
```

The Dockerfile uses a multi-stage build:
1. **Builder stage**: `rust:latest` with `pkg-config` and `libssl-dev`
2. **Runtime stage**: `ubuntu:24.04` with `ca-certificates`

### Frontend

```bash
docker build -f installer/docker/Dockerfile.frontend -t marvel-app .
```

The frontend Dockerfile:
1. **Builder stage**: `rust:latest` with the `wasm32-unknown-unknown` target and `dioxus-cli` 0.8.0-alpha.4
2. Bundles the app: `dx bundle -p marvel-app --platform web --out-dir /app/dist`
3. **Runtime stage**: `nginx:alpine` serving `/app/dist/public`

The API URL is baked in at build time (default `http://localhost:8080`). The `MARVEL_API_URL` variable set on the `frontend` service in Compose has no effect at runtime.

> **Note**: The `marvel-app` crate uses target-specific dependencies for `reqwest`. On `wasm32` targets, `reqwest` is built with `default-features = false` (no TLS — uses browser's built-in HTTPS). On native targets, it uses the workspace default with `rustls`. The `dioxus` workspace dependency no longer enables the `server` feature (which pulls in `tokio`/`mio` that are incompatible with `wasm32`).

### Docker Compose

```bash
just docker-up
```

This starts three services:
- `postgres` — PostgreSQL 16 (port 5432)
- `api` — Marvel API server (port 8080). It runs `marvel-api migrate --force` before serving.
- `frontend` — Marvel frontend via nginx (port 8081)

For local development with `just dev-api`, start only the database with `just db-up`.

## Feature Flags

### marvel-app Features

| Feature | Default | Description |
|---------|---------|-------------|
| `web` | Yes | Web SSR/fullstack platform |
| `desktop` | No | Desktop platform (Dioxus desktop / wry webview) |
| `ssr` | No | Server-side rendering |

```bash
# Web build (default)
cargo build -p marvel-app

# Desktop build
cargo build -p marvel-app --no-default-features --features desktop

# SSR build
cargo build -p marvel-app --no-default-features --features ssr
```

### marvel-infrastructure Features

| Feature | Default | Description |
|---------|---------|-------------|
| `moka-cache` | Yes | Moka in-memory cache |
| `dashmap-cache` | No | DashMap fallback cache (for offline mode) |
| `offline` | No | Use DashMap cache instead of Moka |

```bash
# Default (Moka cache)
cargo build -p marvel-infrastructure

# Offline mode (DashMap)
cargo build -p marvel-infrastructure --features dashmap-cache
# or
cargo build --workspace --features offline
```

## Build Optimization

The project uses the following release profile optimizations in `Cargo.toml`:

```toml
[profile.release]
lto = true              # Link Time Optimization
codegen-units = 1       # Single codegen unit for better optimization
panic = "abort"         # Smaller binary, no unwind tables

[profile.release.package."*"]
opt-level = 3           # Maximum optimization for dependencies

[profile.dev]
opt-level = 1           # Faster debug builds
```

## Build Verification

After building, verify the binaries:

```bash
# Check API binary
./target/release/marvel-api --help

# Check frontend binary
./target/release/marvel-app --help

# Check CLI binary
./target/release/marvel-cli --help
```
