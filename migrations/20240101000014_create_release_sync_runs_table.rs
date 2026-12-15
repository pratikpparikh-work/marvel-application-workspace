use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
CREATE TABLE release_sync_runs (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind         TEXT NOT NULL,
    status       TEXT NOT NULL DEFAULT 'running'
                 CHECK (status IN ('running', 'success', 'partial', 'failed', 'skipped', 'abandoned')),
    started_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at  TIMESTAMPTZ,
    total        INTEGER NOT NULL DEFAULT 0,
    created      INTEGER NOT NULL DEFAULT 0,
    updated      INTEGER NOT NULL DEFAULT 0,
    failed       INTEGER NOT NULL DEFAULT 0,
    pending      INTEGER NOT NULL DEFAULT 0,
    omdb_calls   INTEGER NOT NULL DEFAULT 0,
    messages     JSONB NOT NULL DEFAULT '[]'::jsonb
);

CREATE UNIQUE INDEX idx_release_sync_runs_one_running ON release_sync_runs(kind) WHERE status = 'running';
CREATE INDEX idx_release_sync_runs_kind_started ON release_sync_runs(kind, started_at DESC);

CREATE TABLE release_date_history (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    release_id  UUID NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    old_date    DATE NOT NULL,
    new_date    DATE NOT NULL,
    source      TEXT NOT NULL,
    changed_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_release_date_history_release ON release_date_history(release_id, changed_at DESC);

CREATE TABLE external_api_usage (
    service  TEXT NOT NULL,
    day      DATE NOT NULL,
    calls    INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (service, day)
);
"##;
