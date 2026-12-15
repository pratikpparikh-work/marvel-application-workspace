# Contributing Guide

This guide covers the conventions, rules, and processes for contributing to the Marvel Character Manager.

## Architecture Rules

The project follows a strict 3-layer (clean/hexagonal) architecture with unidirectional dependencies:

```
core → domain → application → infrastructure → api/app
```

### Dependency Direction

1. **core** has no dependencies on any other project crate
2. **domain** depends only on **core**
3. **application** depends on **core** and **domain** (defines traits, domain implements)
4. **infrastructure** depends on **core**, **domain**, and **application** (implements traits)
5. **api** (and **app**) depends on all layers (presentation layer)

### No Upward Dependencies

- Infrastructure **never** imports application
- Application defines traits; infrastructure implements them
- Domain has no infrastructure dependencies (pure Rust, no DB or HTTP crates)
- All cross-crate types must be defined in **core** or **domain**

## Code Style

### Formatting

```bash
cargo fmt --all        # Format all code
cargo fmt --all -- --check  # Check formatting (CI)
```

- Use `rustfmt` default formatting
- No manual indentation or spacing adjustments

### Comments

- **No comments** unless explicitly needed for complex logic
- Prefer self-documenting code with clear names

### Logging

- Use `tracing` for all logging
- Levels: `info`, `warn`, `error` (avoid `debug`/`trace` in production code)
- Example: `tracing::info!("Starting server on {}:{}", host, port)`

### Error Handling

- Use `thiserror` for error types (in **core**)
- Use `anyhow` for application-level error handling in main binaries
- All errors should map to `AppError` with appropriate `ErrorCategory`

### Async Traits

- Use `async_trait` for trait async methods

## Commit Format

Use conventional commits:

| Prefix | Purpose |
|--------|---------|
| `feat:` | New feature |
| `fix:` | Bug fix |
| `refactor:` | Code refactoring |
| `test:` | Test additions |
| `docs:` | Documentation |
| `chore:` | Maintenance tasks |

### Examples

```bash
feat: add character search by alias
fix: handle null affiliation in character response
refactor: extract character service trait
test: add pagination tests for character list
docs: add API reference for character endpoints
chore: update dependencies
```

## Branch Naming

| Pattern | Purpose |
|---------|---------|
| `feature/<description>` | New features |
| `fix/<description>` | Bug fixes |
| `docs/<description>` | Documentation changes |

## Testing Requirements

### Unit Tests

- Every source file should have inline `#[cfg(test)]` modules
- Tests should cover:
  - Happy path scenarios
  - Edge cases
  - Error conditions
  - Constants and configuration values

### Integration Tests

- Located in `test/integration/`
- Use the test database (`marvel_test`)
- Each test uses a transaction that is rolled back
- Test fixtures: `test/fixtures/`

### Running Tests

```bash
just test           # All tests
just ci             # fmt-check + clippy + test
just test-core      # Core crate only
just test-domain    # Domain crate only
just test-api       # API crate only
```

## CI Checks

The CI pipeline runs:

```bash
just ci
# Which runs:
cargo fmt --all -- --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
```

All three must pass before merging.

## Development Workflow

1. Create a feature branch: `git checkout -b feature/my-feature`
2. Make changes following the architecture rules and code style
3. Add unit tests for new logic
4. Run `just ci` to verify everything passes
5. Commit with conventional commit format
6. Push and create a pull request

## Key Source Files

| File | Purpose |
|------|---------|
| `AGENTS.md` | Development conventions and commands |
| `justfile` | Task runner commands |
| `Cargo.toml` | Workspace configuration |
| `config/*.toml` | Configuration defaults |
| `crates/marvel-core/src/constants.rs` | All constants |
| `crates/marvel-api/src/app.rs` | All API routes |
| `crates/marvel-app/src/app.rs` | Frontend routes |
| `crates/marvel-cli/src/main.rs` | CLI entry point and command definitions |
| `migrations/*.rs` | Database schema (forward-only Laravel-Rust migrations) |
| `test/conftest.rs` | Test setup utilities |
| `test/integration/*.rs` | Integration tests |
