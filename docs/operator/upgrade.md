# Upgrade Guide

This guide covers upgrading the Marvel Character Manager to a new version.

## Pre-Upgrade Checklist

1. **Review release notes**: Check for breaking changes, migration requirements, and new features
2. **Back up the database**: See [Backup and Restore Guide](backup-restore.md)
3. **Back up configuration**: Copy `.env` and `config/` directory
4. **Check system requirements**: Ensure the target system meets any new requirements
5. **Schedule downtime**: If breaking changes require it

## Upgrade Steps

### 1. Pull Latest Code

```bash
cd /opt/marvel  # or your installation directory
git pull origin main
```

### 2. Check for New Migrations

```bash
# List new migration files
ls -la migrations/

# Check if migrations are pending
sqlx migrate info
```

### 3. Build Release Binary

```bash
just release
# or
cargo build --workspace --release
```

### 4. Run Database Migrations

> **Important**: Run migrations BEFORE starting the new version if there are schema changes.

```bash
just migrate
# or
sqlx migrate run
```

### 5. Update Binary

#### Systemd Deployment

```bash
# Copy new binary
cp target/release/marvel-api /usr/local/bin/

# Restart service
sudo systemctl restart marvel-api
```

#### Docker Deployment

```bash
# Rebuild and restart containers
docker-compose down
docker-compose build
docker-compose up -d
```

#### Manual Deployment

```bash
# Copy new binary
scp target/release/marvel-api user@server:/usr/local/bin/

# Restart service
ssh user@server "sudo systemctl restart marvel-api"
```

### 6. Verify Health

```bash
# Check service status
sudo systemctl status marvel-api

# Check health endpoint
curl http://localhost:8080/api/v1/health

# Check logs for errors
sudo journalctl -u marvel-api -n 50 --no-pager
```

### 7. Verify Functionality

```bash
# Test authentication
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@marvel-app.example.com","password":"..."}'

# Test character listing
curl http://localhost:8080/api/v1/characters \
  -H "Authorization: Bearer <access_token>"
```

## Rollback Procedure

If the upgrade fails or causes issues:

### 1. Stop the New Version

```bash
sudo systemctl stop marvel-api
```

### 2. Restore the Old Binary

```bash
# If you kept a backup
cp /usr/local/bin/marvel-api.backup /usr/local/bin/marvel-api

# Or rebuild from the old version
git checkout <old-version-tag>
just release
cp target/release/marvel-api /usr/local/bin/
```

### 3. Revert Database Migrations (if needed)

> **Warning**: Only revert migrations if the new version made schema changes that are incompatible with the old version.

```bash
# Revert the last migration
just migrate-revert

# Revert multiple migrations if needed
sqlx migrate revert
```

### 4. Restore Database from Backup (if needed)

If migrations cannot be reverted cleanly:

```bash
# Restore from backup
dropdb -U marvel marvel
createdb -O marvel marvel
psql -h localhost -U marvel -d marvel < backup.sql
```

### 5. Restart the Old Version

```bash
sudo systemctl start marvel-api
```

### 6. Verify

```bash
sudo systemctl status marvel-api
curl http://localhost:8080/api/v1/health
```

## Configuration Changes

### Environment Variables

If new environment variables are introduced:
1. Update `.env` or the systemd service file
2. Restart the service

### Config Files

If the config file format changes:
1. Compare `config/default.toml` with your custom config
2. Update any new or changed settings
3. Restart the service

## Frontend Updates

### Web Frontend

If using Docker Compose:

```bash
docker-compose up -d --build frontend
```

### Desktop Frontend

Rebuild the desktop app with the latest code:

```bash
cargo build -p marvel-app --no-default-features --features desktop --release
```

## Breaking Changes

### Common Breaking Changes

| Change | Impact | Mitigation |
|--------|--------|------------|
| Database schema changes | Requires migration | Run migrations before upgrade |
| New required env vars | Server fails to start | Add new env vars before upgrade |
| API endpoint changes | Frontend breaks | Deploy frontend and backend together |
| Config format changes | Config not loaded | Update config files |
| Dependency upgrades | Potential runtime issues | Test in staging first |

## Version Management

### Checking Current Version

```bash
# API version
marvel-api --version

# Or check health endpoint
curl http://localhost:8080/api/v1/health
# Returns: {"status":"ok","version":"0.1.0"}
```

### Git Tags

Releases are tagged in git:

```bash
# List tags
git tag -l

# Checkout a specific version
git checkout v0.2.0

# Return to main
git checkout main
```

## Post-Upgrade

### Monitor

1. Check logs for errors: `sudo journalctl -u marvel-api -f`
2. Monitor health: `curl http://localhost:8080/api/v1/health`
3. Monitor performance: CPU, memory, database connections
4. Monitor error rate: `journalctl -u marvel-api | grep ERROR`

### Clean Up

1. Remove old backup binaries
2. Update documentation if needed
3. Notify users of any changes

## Questions?

If you encounter issues during upgrade:
1. Check the [Troubleshooting Guide](troubleshooting.md)
2. Review the release notes
3. Check for known issues in the project's issue tracker
