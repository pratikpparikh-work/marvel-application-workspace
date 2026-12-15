use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
CREATE TABLE releases (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    kind                  TEXT NOT NULL CHECK (kind IN ('comic', 'movie')),
    title                 TEXT NOT NULL,
    release_date          DATE NOT NULL,
    release_date_override DATE,
    source                TEXT NOT NULL,
    external_id           TEXT NOT NULL,
    image_url             TEXT,
    description           TEXT,
    series                TEXT,
    issue_number          TEXT,
    is_variant            BOOLEAN NOT NULL DEFAULT false,
    creators              TEXT[] NOT NULL DEFAULT '{}',
    price_cents           INTEGER,
    foc_date              DATE,
    runtime_minutes       INTEGER,
    rated                 TEXT,
    director              TEXT,
    genres                TEXT[] NOT NULL DEFAULT '{}',
    imdb_rating           NUMERIC(3,1),
    status                TEXT NOT NULL DEFAULT 'released' CHECK (status IN ('released', 'announced', 'cancelled')),
    sync_state            TEXT NOT NULL DEFAULT 'ok' CHECK (sync_state IN ('ok', 'pending', 'needs_review', 'stale')),
    last_seen_at          TIMESTAMPTZ,
    enriched_at           TIMESTAMPTZ,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    imdb_id               TEXT UNIQUE,
    UNIQUE (source, external_id)
);

CREATE TABLE release_characters (
    release_id   UUID NOT NULL REFERENCES releases(id) ON DELETE CASCADE,
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    PRIMARY KEY (release_id, character_id)
);

CREATE INDEX idx_release_characters_character ON release_characters(character_id);
CREATE INDEX idx_releases_date ON releases(release_date);
CREATE INDEX idx_releases_kind_date ON releases(kind, release_date) WHERE NOT is_variant;
"##;
