# Backup and Restore Guide

This guide covers backing up and restoring the Marvel Character Manager database and configuration.

## Database Backups

### PostgreSQL Backup

#### Using pg_dump

```bash
# Full database backup
pg_dump -h localhost -U marvel -d marvel > backup_$(date +%Y%m%d_%H%M%S).sql

# Compressed backup
pg_dump -h localhost -U marvel -d marvel | gzip > backup_$(date +%Y%m%d_%H%M%S).sql.gz

# Backup with specific format (custom format, smaller and faster)
pg_dump -h localhost -U marvel -d marvel -Fc > backup_$(date +%Y%m%d_%H%M%S).dump
```

#### Using Docker

```bash
# Backup from Docker PostgreSQL container
docker exec postgres pg_dump -U marvel marvel > backup_$(date +%Y%m%d_%H%M%S).sql

# Compressed backup
docker exec postgres pg_dump -U marvel marvel | gzip > backup_$(date +%Y%m%d_%H%M%S).sql.gz
```

### Automated Backups

Set up a cron job for regular backups:

```bash
# Edit crontab
crontab -e

# Daily backup at 2 AM
0 2 * * * pg_dump -h localhost -U marvel -d marvel | gzip > /backups/marvel_$(date +\%Y\%m\%d).sql.gz

# Weekly full backup (Sunday at 1 AM)
0 1 * * 0 pg_dump -h localhost -U marvel -d marvel -Fc > /backups/marvel_weekly_$(date +\%Y\%m\%d).dump

# Monthly backup retention (keep last 30 days)
0 3 1 * * find /backups -name "marvel_*.sql.gz" -mtime +30 -delete
```

### Backup Verification

Always verify your backups:

```bash
# For SQL dump
psql -h localhost -U marvel -d marvel_test < backup.sql

# For custom format dump
pg_restore -h localhost -U marvel -d marvel_test --list backup.dump | head -20
```

## Database Restore

### Restoring from SQL Dump

```bash
# Drop and recreate the database
dropdb -U marvel marvel
createdb -O marvel marvel

# Run migrations
just migrate

# Restore from backup
psql -h localhost -U marvel -d marvel < backup.sql
```

### Restoring from Custom Format Dump

```bash
# Drop and recreate the database
dropdb -U marvel marvel
createdb -O marvel marvel

# Run migrations (to create schema)
just migrate

# Restore from backup
pg_restore -h localhost -U marvel -d marvel backup.dump
```

### Restoring to a Different Database

```bash
# Restore to a different database name
pg_restore -h localhost -U marvel -d marvel_restore backup.dump
```

### Docker Restore

```bash
# Restore from backup to Docker PostgreSQL
docker exec -i postgres psql -U marvel -d marvel < backup.sql
```

After a restore, the API container applies any migrations newer than the backup the next time it starts. For systemd installs, run `marvel-api migrate --force` before starting the service.

## Configuration Backups

### What to Back Up

| File/Directory | Description |
|----------------|-------------|
| `.env` | Environment variables (contains secrets) |
| `config/` | TOML configuration files |
| `migrations/` | Database migration files |

### Backing Up Configuration

```bash
# Back up config directory
tar czf config_backup_$(date +%Y%m%d_%H%M%S).tar.gz .env config/ migrations/

# Or copy individually
cp .env .env.backup.$(date +%Y%m%d)
cp -r config/ config_backup_$(date +%Y%m%d)/
```

### Restoring Configuration

```bash
# Restore config
cp .env.backup.20240101 .env
cp -r config_backup_20240101/* config/
```

## Cache Considerations

### Moka Cache (In-Memory)

- **No backup needed**: The Moka cache is in-memory only
- **Ephemeral**: Cache is cleared when the server restarts
- **Self-healing**: Cache is automatically repopulated on subsequent requests

### DashMap Cache (Offline Mode)

- **No backup needed**: The DashMap cache is in-memory only
- **Ephemeral**: Cache is cleared when the server restarts
- **Self-healing**: Cache is automatically repopulated on subsequent requests

## Docker Volume Backups

### PostgreSQL Data Volume

```bash
# Back up the PostgreSQL data volume
docker run --rm \
  -v marvel_postgres_data:/data \
  -v $(pwd):/backup \
  alpine tar czf /backup/postgres_data_$(date +%Y%m%d_%H%M%S).tar.gz /data

# Restore the PostgreSQL data volume
docker run --rm \
  -v marvel_postgres_data:/data \
  -v $(pwd):/backup \
  alpine tar xzf /backup/postgres_data_20240101_000000.tar.gz
```

## Disaster Recovery Plan

### 1. Database Failure

1. Restore the latest database backup:
   ```bash
   dropdb -U marvel marvel
   createdb -O marvel marvel
   just migrate
   psql -h localhost -U marvel -d marvel < latest_backup.sql
   ```

2. Restart the API server:
   ```bash
   sudo systemctl restart marvel-api
   ```

3. Verify:
   ```bash
   curl http://localhost:8080/api/v1/health
   ```

### 2. Configuration Loss

1. Restore configuration from backup:
   ```bash
   cp config_backup_20240101/* config/
   cp .env.backup.20240101 .env
   ```

2. Verify environment variables:
   ```bash
   cat .env
   ```

3. Restart the service:
   ```bash
   sudo systemctl restart marvel-api
   ```

### 3. Complete Server Failure

1. Provision a new server
2. Install dependencies (Rust, PostgreSQL, Docker)
3. Restore configuration files
4. Restore database from backup
5. Rebuild and deploy the application:
   ```bash
   just release
   sudo ./installer/install.sh
   sudo systemctl start marvel-api
   ```

## Backup Best Practices

1. **Automate**: Use cron jobs for regular backups
2. **Off-site storage**: Copy backups to cloud storage (S3, GCS, etc.)
3. **Encryption**: Encrypt sensitive backups
4. **Retention**: Keep daily backups for 7 days, weekly for 4 weeks, monthly for 3 months
5. **Verification**: Regularly test restore procedures
6. **Documentation**: Keep this guide accessible during emergencies
7. **Secrets management**: Never commit `.env` with real secrets to version control
