use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
ALTER TABLE characters ADD COLUMN image_url TEXT;
ALTER TABLE characters ADD COLUMN external_id TEXT;
CREATE UNIQUE INDEX idx_characters_external_id ON characters(external_id) WHERE external_id IS NOT NULL;
"##;
