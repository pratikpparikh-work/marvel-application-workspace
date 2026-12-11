use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
CREATE TABLE characters (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    alias         TEXT NOT NULL,
    real_name     TEXT NOT NULL,
    description   TEXT,
    alignment     TEXT NOT NULL CHECK (alignment IN ('hero', 'villain', 'anti_hero')),
    status        TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired', 'deceased')),
    affiliation_id UUID REFERENCES teams(id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_characters_affiliation ON characters(affiliation_id);
CREATE INDEX idx_characters_alignment ON characters(alignment);
CREATE INDEX idx_characters_status ON characters(status);
CREATE INDEX idx_characters_alias_trgm ON characters USING gin(alias gin_trgm_ops);
"##;
