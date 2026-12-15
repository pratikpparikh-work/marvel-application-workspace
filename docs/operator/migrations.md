# Migration Guide

This guide covers running, checking, and creating database migrations.

Migrations are managed by the Laravel-Rust framework that `marvel-api` is built on. They are Rust files that are **compiled into the `marvel-api` binary** and run through `marvel-api` console commands. There is no separate migration CLI to install.

## Key Facts

| Topic | Behaviour |
|-------|-----------|
| Location | `migrations/*.rs` at the repository root |
| Embedding | `laravel::db::migrations!(pub fn migrations = "../../migrations")` in `crates/marvel-api/src/bootstrap.rs` embeds every file at **build time**. A new or changed migration needs a rebuild (or a new Docker image) before it can run. |
| Direction | **Forward-only.** There is no revert command. To undo a change, add a new migration that reverses it. |
| Tracking table | `migrations` (columns `migration`, `batch`) in the application database |
| Production guard | In production, `migrate` asks for confirmation. Pass `--force` in scripts and containers. |
| Docker Compose | The `api` container runs `marvel-api migrate --force` before it starts serving, on **every** start |
| Systemd | Migrations are **not** run automatically. Run `marvel-api migrate --force` before restarting the service. |

## Migration Files

Each file exposes one async function that receives a transaction and runs SQL:

| File | Description |
|------|-------------|
| `20240101000000_create_users_table.rs` | Users table with role check constraint |
| `20240101000001_create_teams_table.rs` | Teams table |
| `20240101000002_create_characters_table.rs` | Characters table with GIN trigram index |
| `20240101000003_create_powers_table.rs` | Powers table with category check |
| `20240101000004_create_character_powers_table.rs` | Character-powers junction table |
| `20240101000005_create_appearances_table.rs` | Appearances table with media type check |
| `20240101000006_create_favorites_table.rs` | Favorites junction table |
| `20240101000007_create_custom_rosters_table.rs` | Custom rosters table |
| `20240101000008_create_roster_characters_table.rs` | Roster-characters junction table |
| `20240101000009_seed_data.rs` | Seed data: teams, powers, characters, appearances, admin user, favorites, roster |
| `20240101000010_add_character_image_and_external_id.rs` | Adds `characters.image_url` and `characters.external_id` (unique when not null) |
| `20240101000011_create_revoked_tokens_table.rs` | `revoked_tokens` table used by logout |

## Commands

| Task | just recipe | Direct command |
|------|-------------|----------------|
| Run pending migrations | `just migrate` | `cargo run -p marvel-api -- migrate` |
| Run on the test database | `just migrate-test` | `MARVEL_ENV=test cargo run -p marvel-api -- migrate` |
| Show status | `just migrate-status` | `cargo run -p marvel-api -- migrate:status` |
| Create a migration | `just migrate-create name="add_new_column"` | `cargo run -p marvel-api -- make:migration add_new_column` |
| Drop everything and re-run (destructive) | `just migrate-reset` | `cargo run -p marvel-api -- migrate:fresh` |

With an installed binary, drop the `cargo run -p marvel-api --` prefix:

```bash
marvel-api migrate --force
marvel-api migrate:status
```

The database URL comes from the normal configuration (`MARVEL_DATABASE__URL`, or `DATABASE_URL` which overrides it). See the [Configuration Guide](configuration.md).

`marvel-api list` shows every framework command, and `marvel-api help <command>` describes one.

## Creating a New Migration

1. Generate the file:

   ```bash
   just migrate-create name="add_new_column"
   ```

   > **Check the output path.** The framework's default target is `database/migrations/` with a `YYYY_MM_DD_HHMMSS_` prefix, while this repository keeps migrations in `migrations/` with a `YYYYMMDDHHMMSS_` prefix. Move and rename the generated file if needed so it sorts after the existing ones.

2. Write the migration using the same shape as the existing files:

   ```rust
   use laravel::db::Transaction;

   pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
       tx.query(SQL).unprepared().await?;
       Ok(())
   }

   const SQL: &str = r##"
   ALTER TABLE characters ADD COLUMN new_column TEXT;
   CREATE INDEX idx_characters_new_column ON characters(new_column);
   "##;
   ```

3. Rebuild and run it: `just migrate`.
4. For Docker, rebuild the API image (`docker-compose -f installer/docker/docker-compose.yml up -d --build api`). The container applies the new migration when it starts.

Never edit a migration that has already run anywhere that matters. Add a new one instead.

## Undoing a Migration

Migrations only run forward. To undo a schema change:

- **Development:** `just migrate-reset` drops all tables and runs every migration again (all data is lost, then seed data is re-inserted).
- **Anywhere with data you need:** write a new migration that reverses the change, or restore from a backup taken before the upgrade (see [Backup & Restore](backup-restore.md)).

## Docker Compose

Postgres no longer mounts `migrations/` into `/docker-entrypoint-initdb.d`. Instead, the `api` service waits for Postgres to be healthy and then runs:

```yaml
command: ["sh", "-c", "marvel-api migrate --force && exec marvel-api"]
```

Consequences:

- Pending migrations are applied every time the API container starts, not only on a fresh volume.
- If a migration fails, the API container exits. Check `docker-compose -f installer/docker/docker-compose.yml logs api`.
- Because migrations are embedded, `docker-compose up -d --build api` is needed to pick up new migration files.

To run migrations by hand against the Compose database from your machine:

```bash
just db-up
MARVEL_DATABASE__URL=postgres://marvel:marvel@localhost/marvel just migrate
```

## Test Database

```bash
just migrate-test
```

The test database (`marvel_test`) is configured in `config/test.toml`:

```toml
[database]
url = "postgres://marvel:marvel@localhost/marvel_test"
pool_size = 5
```

## Seed Data

`20240101000009_seed_data.rs` inserts:

- **3 teams**: Avengers, X-Men, Guardians of the Galaxy
- **8 powers**: Super Strength, Flight, Energy Blast, Telepathy, Cosmic Awareness, Genius Intellect, Durability, Web-Slinging
- **12 characters**: Spider-Man, Iron Man, Captain America, Thor, Thanos, Wolverine, Storm, Deadpool, Star-Lord, Gamora, Green Goblin, Loki
- **12 appearances**: Various comics, films, TV shows
- **Character-power associations**
- **1 admin user**: `admin@marvel-app.example.com` with a seeded password hash
- **2 favorites**: Admin's favorites (Spider-Man, Iron Man)
- **1 roster**: "My Hero Team" with 4 characters (Spider-Man, Iron Man, Captain America, Thor)

## Troubleshooting

### Checking what has run

```bash
just migrate-status
# or, in SQL
psql -U marvel -d marvel -c "SELECT migration, batch FROM migrations ORDER BY migration;"
```

### A migration failed halfway

Each migration runs in a transaction, so a failed migration leaves no partial schema and is not recorded. Fix the migration (it has not run anywhere yet), rebuild, and run `just migrate` again.

### "No pending migrations found" but a new file exists

The binary was built before the file was added. Rebuild (`cargo build -p marvel-api`, or `--build` for Docker) and run again.

See the [Troubleshooting Guide](../troubleshooting.md#migration-errors) for more.
