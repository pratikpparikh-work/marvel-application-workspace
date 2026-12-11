use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
CREATE TABLE appearances (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    title        TEXT NOT NULL,
    media_type   TEXT NOT NULL CHECK (media_type IN ('comic', 'film', 'tv', 'game')),
    release_date DATE,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_appearances_character ON appearances(character_id);
CREATE INDEX idx_appearances_media_type ON appearances(media_type);
"##;
