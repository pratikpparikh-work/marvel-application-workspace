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

### Desktop

```bash
# Build and run desktop app
cargo run -p marvel-app --no-default-features --features desktop
```

The desktop binary will be at `target/release/marvel-app`.

### Web Server (SSR)

```bash
# Default build (web features enabled by default)
cargo run -p marvel-app
```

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
1. **Builder stage**: `rust:latest` with `wasm32-unknown-unknown` target and `wasm-bindgen-cli`
2. Builds WASM: `cargo build -p marvel-app --target wasm32-unknown-unknown --release`
3. Generates JS glue: `wasm-bindgen ... --target web`
4. Copies CSS from `crates/marvel-app/assets/css/`
5. Creates `index.html` with WASM loader script
6. **Runtime stage**: `nginx:alpine` serving the WASM bundle, JS glue, and CSS

> **Note**: The `marvel-app` crate uses target-specific dependencies for `reqwest`. On `wasm32` targets, `reqwest` is built with `default-features = false` (no TLS — uses browser's built-in HTTPS). On native targets, it uses the workspace default with `rustls`. The `dioxus` workspace dependency no longer enables the `server` feature (which pulls in `tokio`/`mio` that are incompatible with `wasm32`).

### Docker Compose

```bash
just docker-up
```

This starts three services:
- `postgres` — PostgreSQL 16 (port 5432)
- `api` — Marvel API server (port 8080)
- `frontend` — Marvel frontend via nginx (port 8081)

## Feature Flags

### marvel-app Features

| Feature | Default | Description |
|---------|---------|-------------|
| `web` | Yes | Web SSR/fullstack platform |
| `desktop` | No | Desktop platform (tauri-based) |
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
