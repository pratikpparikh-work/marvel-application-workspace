use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
CREATE TABLE character_powers (
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    power_id     UUID NOT NULL REFERENCES powers(id) ON DELETE CASCADE,
    PRIMARY KEY (character_id, power_id)
);
"##;
