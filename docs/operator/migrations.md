# Migration Guide

This guide covers running, reverting, and creating database migrations.

## Migration Files

Migrations are stored in the `migrations/` directory as SQL files with timestamped names:

| File | Description |
|------|-------------|
| `20240101000000_create_users_table.sql` | Users table with role check constraint |
| `20240101000001_create_teams_table.sql` | Teams table |
| `20240101000002_create_characters_table.sql` | Characters table with GIN trigram index |
| `20240101000003_create_powers_table.sql` | Powers table with category check |
| `20240101000004_create_character_powers_table.sql` | Character-powers junction table |
| `20240101000005_create_appearances_table.sql` | Appearances table with media type check |
| `20240101000006_create_favorites_table.sql` | Favorites junction table |
| `20240101000007_create_custom_rosters_table.sql` | Custom rosters table |
| `20240101000008_create_roster_characters_table.sql` | Roster-characters junction table |
| `20240101000009_seed_data.sql` | Seed data: teams, powers, characters, appearances, admin user, favorites, roster |

## Running Migrations

### Using justfile

```bash
just migrate
```

### Using sqlx CLI directly

```bash
# Development database
sqlx migrate run

# Test database
MARVEL_ENV=test sqlx migrate run

# Custom database URL
DATABASE_URL=postgres://user:pass@host/db sqlx migrate run

# Custom source directory
sqlx migrate run --source migrations
```

### Using the API server

The API server checks the database connection on startup but does not automatically run migrations. Migrations must be run separately before starting the server.

## Checking Migration Status

```bash
# List applied migrations
sqlx migrate info

# Check SQLx version and migration status
sqlx migrate info --source migrations
```

The `sqlx_migrations` table in the database tracks applied migrations.

## Reverting Migrations

### Using justfile

```bash
just migrate-revert
```

This reverts the last applied migration.

### Using sqlx CLI directly

```bash
sqlx migrate revert
```

### Reverting Multiple Migrations

```bash
# Revert the last 3 migrations
sqlx migrate revert -- -- -3
```

## Creating New Migrations

### Using justfile

```bash
just migrate-create name="add_new_column"
```

This creates a new file: `migrations/YYYYMMDDHHMMSS_add_new_column.sql`

### Using sqlx CLI directly

```bash
sqlx migrate add --source migrations add_new_column
```

### Migration File Template

```sql
-- Migration: add_new_column
-- Description: Add a new column to the characters table

ALTER TABLE characters
ADD COLUMN new_column TEXT;

CREATE INDEX idx_characters_new_column ON characters(new_column);
```

## Resetting the Database

### Drop and Recreate

```bash
just migrate-reset
```

This runs:
```bash
sqlx database drop --force
sqlx migrate run
```

### Manual Reset

```bash
# Drop the database
dropdb -U marvel marvel

# Recreate
createdb -O marvel marvel

# Run migrations
just migrate
```

## Docker Migrations

### Running Migrations Against Docker PostgreSQL

```bash
# Run migrations against the Docker PostgreSQL container
docker exec -it <postgres-container> psql -U marvel -d marvel -c "\i /docker-entrypoint-initdb.d/20240101000000_create_users_table.sql"
```

### Migrations in Docker Compose

The Docker Compose setup mounts the `migrations/` directory into the PostgreSQL container:

```yaml
volumes:
  - ../../migrations:/docker-entrypoint-initdb.d
```

This means migrations run automatically when the PostgreSQL container starts for the first time.

## Test Database

### Running Migrations on Test Database

```bash
# Set environment to test
MARVEL_ENV=test sqlx migrate run

# Or use justfile
just migrate-test
```

The test database (`marvel_test`) is configured in `config/test.toml`:

```toml
[database]
url = "postgres://marvel:marvel@localhost/marvel_test"
pool_size = 5
```

## Seed Data

The final migration (`20240101000009_seed_data.sql`) inserts:

- **3 teams**: Avengers, X-Men, Guardians of the Galaxy
- **8 powers**: Super Strength, Flight, Energy Blast, Telepathy, Cosmic Awareness, Genius Intellect, Durability, Web-Slinging
- **12 characters**: Spider-Man, Iron Man, Captain America, Thor, Thanos, Wolverine, Storm, Deadpool, Star-Lord, Gamora, Green Goblin, Loki
- **12 appearances**: Various comics, films, TV shows
- **24 character-power associations**: Linking characters to their powers
- **1 admin user**: `admin@marvel-app.example.com` with seeded password hash
- **2 favorites**: Admin's favorites (Spider-Man, Iron Man)
- **1 roster**: "My Hero Team" with 4 characters (Spider-Man, Iron Man, Captain America, Thor)

## Troubleshooting

### Migration Already Applied

If you get a "migration already applied" error:

```bash
# Check applied migrations
sqlx migrate info

# Manually insert the migration record if needed
psql -d marvel -c "INSERT INTO sqlx_migrations (version, dirty) VALUES (<version>, false);"
```

### Migration Conflicts

If migrations are out of order or conflicting:

1. Check the `sqlx_migrations` table
2. Revert problematic migrations
3. Fix the migration files
4. Re-run migrations

See the [Troubleshooting Guide](../troubleshooting.md#migration-errors) for more details.
