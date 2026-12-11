use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(SQL).unprepared().await?;
    Ok(())
}

const SQL: &str = r##"
-- Seed data for Marvel Character Application
-- This migration inserts sample data for testing the application

-- Insert sample teams
INSERT INTO teams (id, name, description, created_at, updated_at) VALUES
    (gen_random_uuid(), 'Avengers', 'Earth''s mightiest heroes', NOW(), NOW()),
    (gen_random_uuid(), 'X-Men', 'Mutant superhero team', NOW(), NOW()),
    (gen_random_uuid(), 'Guardians of the Galaxy', 'Intergalactic superhero team', NOW(), NOW());

-- Insert sample powers
INSERT INTO powers (id, name, description, category, created_at, updated_at) VALUES
    (gen_random_uuid(), 'Super Strength', 'Enhanced physical strength', 'physical', NOW(), NOW()),
    (gen_random_uuid(), 'Flight', 'Ability to fly through the air', 'physical', NOW(), NOW()),
    (gen_random_uuid(), 'Energy Blast', 'Projection of destructive energy', 'energy', NOW(), NOW()),
    (gen_random_uuid(), 'Telepathy', 'Mind reading and mental manipulation', 'mental', NOW(), NOW()),
    (gen_random_uuid(), 'Cosmic Awareness', 'Omnipresent cosmic consciousness', 'cosmic', NOW(), NOW()),
    (gen_random_uuid(), 'Genius Intellect', 'Exceptional intelligence and technological expertise', 'mental', NOW(), NOW()),
    (gen_random_uuid(), 'Durability', 'Enhanced resistance to damage', 'physical', NOW(), NOW()),
    (gen_random_uuid(), 'Web-Slinging', 'Ability to shoot and swing on webs', 'physical', NOW(), NOW());

-- Insert sample characters
WITH avengers_team AS (SELECT id FROM teams WHERE name = 'Avengers' LIMIT 1),
     xmen_team AS (SELECT id FROM teams WHERE name = 'X-Men' LIMIT 1),
     guardians_team AS (SELECT id FROM teams WHERE name = 'Guardians of the Galaxy' LIMIT 1)
INSERT INTO characters (id, alias, real_name, description, alignment, status, affiliation_id, created_at, updated_at) VALUES
    (gen_random_uuid(), 'Spider-Man', 'Peter Parker', 'Your friendly neighborhood Spider-Man', 'hero', 'active', (SELECT id FROM avengers_team), NOW(), NOW()),
    (gen_random_uuid(), 'Iron Man', 'Tony Stark', 'Genius billionaire playboy philanthropist', 'hero', 'deceased', (SELECT id FROM avengers_team), NOW(), NOW()),
    (gen_random_uuid(), 'Captain America', 'Steve Rogers', 'The first Avenger', 'hero', 'active', (SELECT id FROM avengers_team), NOW(), NOW()),
    (gen_random_uuid(), 'Thor', 'Thor Odinson', 'God of Thunder', 'hero', 'active', (SELECT id FROM avengers_team), NOW(), NOW()),
    (gen_random_uuid(), 'Thanos', 'Thanos', 'Mad titan seeking balance', 'villain', 'active', NULL, NOW(), NOW()),
    (gen_random_uuid(), 'Wolverine', 'Logan', 'Mutant with regenerative healing factor', 'hero', 'active', (SELECT id FROM xmen_team), NOW(), NOW()),
    (gen_random_uuid(), 'Storm', 'Ororo Munroe', 'Weather manipulator', 'hero', 'active', (SELECT id FROM xmen_team), NOW(), NOW()),
    (gen_random_uuid(), 'Deadpool', 'Wade Wilson', 'Mercenary with regenerative healing', 'anti_hero', 'active', NULL, NOW(), NOW()),
    (gen_random_uuid(), 'Star-Lord', 'Peter Quill', 'Leader of the Guardians', 'hero', 'active', (SELECT id FROM guardians_team), NOW(), NOW()),
    (gen_random_uuid(), 'Gamora', 'Gamora', 'Deadliest woman in the galaxy', 'hero', 'active', (SELECT id FROM guardians_team), NOW(), NOW()),
    (gen_random_uuid(), 'Green Goblin', 'Norman Osborn', 'Spider-Man''s arch-nemesis', 'villain', 'active', NULL, NOW(), NOW()),
    (gen_random_uuid(), 'Loki', 'Loki', 'God of Mischief', 'villain', 'active', NULL, NOW(), NOW());

-- Insert sample appearances
WITH spider_man AS (SELECT id FROM characters WHERE alias = 'Spider-Man' LIMIT 1),
     iron_man AS (SELECT id FROM characters WHERE alias = 'Iron Man' LIMIT 1),
     captain_america AS (SELECT id FROM characters WHERE alias = 'Captain America' LIMIT 1),
     thanos AS (SELECT id FROM characters WHERE alias = 'Thanos' LIMIT 1),
     wolverine AS (SELECT id FROM characters WHERE alias = 'Wolverine' LIMIT 1),
     star_lord AS (SELECT id FROM characters WHERE alias = 'Star-Lord' LIMIT 1)
INSERT INTO appearances (id, character_id, title, media_type, release_date, created_at) VALUES
    (gen_random_uuid(), (SELECT id FROM spider_man), 'Spider-Man: Homecoming', 'film', '2017-07-07', NOW()),
    (gen_random_uuid(), (SELECT id FROM spider_man), 'The Amazing Spider-Man', 'comic', '1963-02-01', NOW()),
    (gen_random_uuid(), (SELECT id FROM spider_man), 'Spider-Man: No Way Home', 'film', '2021-12-17', NOW()),
    (gen_random_uuid(), (SELECT id FROM iron_man), 'Iron Man', 'film', '2008-05-02', NOW()),
    (gen_random_uuid(), (SELECT id FROM iron_man), 'Iron Man #1', 'comic', '1963-03-01', NOW()),
    (gen_random_uuid(), (SELECT id FROM captain_america), 'Captain America: The First Avenger', 'film', '2011-07-22', NOW()),
    (gen_random_uuid(), (SELECT id FROM thanos), 'Avengers: Infinity War', 'film', '2018-04-27', NOW()),
    (gen_random_uuid(), (SELECT id FROM thanos), 'The Infinity Gauntlet', 'comic', '1991-07-01', NOW()),
    (gen_random_uuid(), (SELECT id FROM wolverine), 'X-Men: The Animated Series', 'tv', '1992-10-31', NOW()),
    (gen_random_uuid(), (SELECT id FROM wolverine), 'Wolverine #1', 'comic', '1982-09-01', NOW()),
    (gen_random_uuid(), (SELECT id FROM star_lord), 'Guardians of the Galaxy', 'film', '2014-08-01', NOW()),
    (gen_random_uuid(), (SELECT id FROM star_lord), 'Guardians of the Galaxy Vol. 2', 'film', '2017-05-05', NOW());

-- Insert sample character-powers associations
WITH spider_man AS (SELECT id FROM characters WHERE alias = 'Spider-Man' LIMIT 1),
     iron_man AS (SELECT id FROM characters WHERE alias = 'Iron Man' LIMIT 1),
     captain_america AS (SELECT id FROM characters WHERE alias = 'Captain America' LIMIT 1),
     thor AS (SELECT id FROM characters WHERE alias = 'Thor' LIMIT 1),
     thanos AS (SELECT id FROM characters WHERE alias = 'Thanos' LIMIT 1),
     wolverine AS (SELECT id FROM characters WHERE alias = 'Wolverine' LIMIT 1),
     storm AS (SELECT id FROM characters WHERE alias = 'Storm' LIMIT 1),
     deadpool AS (SELECT id FROM characters WHERE alias = 'Deadpool' LIMIT 1),
     star_lord AS (SELECT id FROM characters WHERE alias = 'Star-Lord' LIMIT 1),
     gamora AS (SELECT id FROM characters WHERE alias = 'Gamora' LIMIT 1),
     green_goblin AS (SELECT id FROM characters WHERE alias = 'Green Goblin' LIMIT 1),
     loki AS (SELECT id FROM characters WHERE alias = 'Loki' LIMIT 1),
     sp_power AS (SELECT id FROM powers WHERE name = 'Super Strength' LIMIT 1),
     flight_power AS (SELECT id FROM powers WHERE name = 'Flight' LIMIT 1),
     energy_power AS (SELECT id FROM powers WHERE name = 'Energy Blast' LIMIT 1),
     telepathy_power AS (SELECT id FROM powers WHERE name = 'Telepathy' LIMIT 1),
     cosmic_power AS (SELECT id FROM powers WHERE name = 'Cosmic Awareness' LIMIT 1),
     genius_power AS (SELECT id FROM powers WHERE name = 'Genius Intellect' LIMIT 1),
     durability_power AS (SELECT id FROM powers WHERE name = 'Durability' LIMIT 1),
     web_power AS (SELECT id FROM powers WHERE name = 'Web-Slinging' LIMIT 1)
INSERT INTO character_powers (character_id, power_id) VALUES
    ((SELECT id FROM spider_man), (SELECT id FROM sp_power)),
    ((SELECT id FROM spider_man), (SELECT id FROM web_power)),
    ((SELECT id FROM spider_man), (SELECT id FROM durability_power)),
    ((SELECT id FROM iron_man), (SELECT id FROM genius_power)),
    ((SELECT id FROM iron_man), (SELECT id FROM flight_power)),
    ((SELECT id FROM iron_man), (SELECT id FROM energy_power)),
    ((SELECT id FROM captain_america), (SELECT id FROM sp_power)),
    ((SELECT id FROM captain_america), (SELECT id FROM durability_power)),
    ((SELECT id FROM thor), (SELECT id FROM sp_power)),
    ((SELECT id FROM thor), (SELECT id FROM flight_power)),
    ((SELECT id FROM thor), (SELECT id FROM energy_power)),
    ((SELECT id FROM thanos), (SELECT id FROM sp_power)),
    ((SELECT id FROM thanos), (SELECT id FROM cosmic_power)),
    ((SELECT id FROM thanos), (SELECT id FROM energy_power)),
    ((SELECT id FROM wolverine), (SELECT id FROM sp_power)),
    ((SELECT id FROM wolverine), (SELECT id FROM durability_power)),
    ((SELECT id FROM storm), (SELECT id FROM energy_power)),
    ((SELECT id FROM deadpool), (SELECT id FROM sp_power)),
    ((SELECT id FROM deadpool), (SELECT id FROM durability_power)),
    ((SELECT id FROM star_lord), (SELECT id FROM energy_power)),
    ((SELECT id FROM gamora), (SELECT id FROM sp_power)),
    ((SELECT id FROM green_goblin), (SELECT id FROM sp_power)),
    ((SELECT id FROM green_goblin), (SELECT id FROM energy_power)),
    ((SELECT id FROM loki), (SELECT id FROM telepathy_power)),
    ((SELECT id FROM loki), (SELECT id FROM energy_power));

-- Insert a sample admin user for testing
INSERT INTO users (id, email, password_hash, role, created_at, updated_at) VALUES
    (gen_random_uuid(), 'admin@marvel-app.example.com', '$argon2id$v=19$m=65536,t=3,p=4$QUFBQUFBQUFBQUFBQUFBQUFBQUFBQQ$Qg2aEYf3HdWBJxWJ5YthTkEmoDZ3aNjd8KAPQSsQUow', 'admin', NOW(), NOW());

-- Insert sample favorites (admin user favorites Spider-Man and Iron Man)
WITH admin_user AS (SELECT id FROM users WHERE email = 'admin@marvel-app.example.com' LIMIT 1),
     spider_man AS (SELECT id FROM characters WHERE alias = 'Spider-Man' LIMIT 1),
     iron_man AS (SELECT id FROM characters WHERE alias = 'Iron Man' LIMIT 1)
INSERT INTO favorites (user_id, character_id, created_at) VALUES
    ((SELECT id FROM admin_user), (SELECT id FROM spider_man), NOW()),
    ((SELECT id FROM admin_user), (SELECT id FROM iron_man), NOW());

-- Insert a sample roster for the admin user
WITH admin_user AS (SELECT id FROM users WHERE email = 'admin@marvel-app.example.com' LIMIT 1)
INSERT INTO custom_rosters (id, user_id, name, created_at, updated_at) VALUES
    (gen_random_uuid(), (SELECT id FROM admin_user), 'My Hero Team', NOW(), NOW());

-- Add characters to the sample roster
WITH admin_user AS (SELECT id FROM users WHERE email = 'admin@marvel-app.example.com' LIMIT 1),
     roster AS (SELECT id FROM custom_rosters WHERE name = 'My Hero Team' LIMIT 1),
     spider_man AS (SELECT id FROM characters WHERE alias = 'Spider-Man' LIMIT 1),
     iron_man AS (SELECT id FROM characters WHERE alias = 'Iron Man' LIMIT 1),
     captain_america AS (SELECT id FROM characters WHERE alias = 'Captain America' LIMIT 1),
     thor AS (SELECT id FROM characters WHERE alias = 'Thor' LIMIT 1)
INSERT INTO roster_characters (roster_id, character_id) VALUES
    ((SELECT id FROM roster), (SELECT id FROM spider_man)),
    ((SELECT id FROM roster), (SELECT id FROM iron_man)),
    ((SELECT id FROM roster), (SELECT id FROM captain_america)),
    ((SELECT id FROM roster), (SELECT id FROM thor));
"##;
