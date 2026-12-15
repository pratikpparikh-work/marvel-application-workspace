# Quick Start Guide

Get started with the Marvel Character Manager in under 5 minutes.

## Accessing the Application

### Web App

1. Ensure the API server is running (see [Developer Setup](../developer/setup.md) if you need to start it)
2. Open your browser:
   - Development (`just dev-app-web`): `http://localhost:3000`
   - Docker Compose (`just docker-up`): `http://localhost:8081`
3. You'll be taken to the login page; after signing in you land on **Characters**

`http://localhost:8080` is the API, not the web app.

### Desktop App

1. Start the desktop app:
   ```bash
   just dev-app
   ```
2. A native desktop window will open with the Marvel Character Manager. Start it with `just dev-app` (which uses `dx`); plain `cargo run` opens an unstyled window.

## Registering an Account

1. Click **Register** in the navigation bar
2. Fill in the registration form:
   - **Email**: Enter a valid email address
    - **Password**: Must be at least 8 characters and at most 128 characters, and must include at least one uppercase letter, one lowercase letter, and one digit
   - **Confirm Password**: Re-enter your password
3. Click **Register**

> **Note**: All new users are assigned the **user** role by default.

## Logging In

1. Click **Login** in the navigation bar
2. Enter your email and password
3. Click **Login**

After logging in:
- Your session is persisted in local storage
- You can browse all characters, teams, and powers
- You can manage your favorites and custom rosters

## First Look

After logging in you land on the **Characters** gallery. The header links to **Characters, Teams, Powers, Favorites and Rosters**, and has search (⌘K), a theme switch and a shortcuts help (?).

See the [App Tour](app-tour.md) for screenshots and every feature.

## Browsing Characters

1. Open **Characters** (or press `g` then `c`)
2. Characters are displayed as portrait cards with alias, real name and an alignment badge
3. Narrow the grid with **Filter by name** or the **All / Heroes / Villains / Anti-heroes** buttons
4. Use the card's ♥ to favorite it, or + to add it to a roster
5. Click a card to open the character's detail page

## Adding Characters

New characters come from SuperheroAPI. Press **⌘K**, type a name, and choose **Search the Superhero API for "…"**. Matches are imported with their portraits and power stats. You can also sync from the API or the CLI, as below.

## Syncing Characters from SuperheroAPI

The application can sync character data from the [SuperheroAPI](https://superheroapi.com/) into the local PostgreSQL database. This requires a valid SuperheroAPI access token configured on the server.

### Prerequisites

- The API server must be running with a valid `SUPERHERO_API_TOKEN` configured
- You must be logged in (see [Logging In](#logging-in) above)

### Testing Sync via curl

1. **Login** to obtain an access token:

   ```bash
   curl -X POST http://localhost:8080/api/v1/auth/login \
     -H "Content-Type: application/json" \
     -d '{"email":"your-email@example.com","password":"your-password"}'
   ```

   Save the `access_token` from the response.

2. **Sync a single character** by SuperheroAPI ID (e.g., `1` for "A-Bomb"):

   ```bash
   curl -X GET http://localhost:8080/api/v1/sync/id/1 \
     -H "Authorization: Bearer <access_token>"
   ```

3. **Search and sync** multiple characters:

   ```bash
   curl -X GET "http://localhost:8080/api/v1/sync/search?q=spider" \
     -H "Authorization: Bearer <access_token>"
   ```

   This searches SuperheroAPI for characters matching "spider" and syncs all results into the local database.

### Testing Sync via the CLI

A Rust CLI tool is available for syncing characters from the command line:

```bash
# Login and save token
cargo run -p marvel-cli -- login \
  --email your-email@example.com \
  --password your-password \
  --api-url http://localhost:8080

# Sync a single character by SuperheroAPI ID
cargo run -p marvel-cli -- sync --id 1

# Search and sync characters
cargo run -p marvel-cli -- search --query "spider"

# Sync all characters from the built-in catalog
cargo run -p marvel-cli -- sync-all --limit 10

# List results
cargo run -p marvel-cli -- list --search "spider"
```

See [CLI Guide](cli.md) for full CLI documentation.

### Verifying Synced Data

After syncing, verify the characters were stored in the database:

```bash
# List all characters via the API
curl http://localhost:8080/api/v1/characters \
  -H "Authorization: Bearer <access_token>"

# Or query PostgreSQL directly
psql -U marvel -d marvel -c "SELECT alias, real_name, alignment FROM characters ORDER BY created_at DESC LIMIT 10;"
```

## Next Steps

- [App Tour](app-tour.md)
- [Managing Characters](characters.md)
- [Managing Teams](teams.md)
- [Managing Powers](powers.md)
- [Managing Favorites](favorites.md)
- [Managing Rosters](rosters.md)
- [Authentication](auth.md)
- [CLI Guide](cli.md)
