CREATE TABLE character_powers (
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    power_id     UUID NOT NULL REFERENCES powers(id) ON DELETE CASCADE,
    PRIMARY KEY (character_id, power_id)
);
