CREATE TABLE roster_characters (
    roster_id    UUID NOT NULL REFERENCES custom_rosters(id) ON DELETE CASCADE,
    character_id UUID NOT NULL REFERENCES characters(id) ON DELETE CASCADE,
    PRIMARY KEY (roster_id, character_id)
);
