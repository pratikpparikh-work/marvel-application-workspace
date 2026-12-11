use serde::{Deserialize, Serialize};

use crate::enums::{Alignment, Status};
use crate::value_objects::{Alias, RealName};
use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub id: Id,
    pub alias: Alias,
    pub real_name: RealName,
    pub description: Option<String>,
    pub alignment: Alignment,
    pub status: Status,
    pub affiliation_id: Option<Id>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub external_id: Option<String>,
    pub timestamps: Timestamp,
}

impl Character {
    pub fn new(
        alias: Alias,
        real_name: RealName,
        description: Option<String>,
        alignment: Alignment,
        status: Status,
        affiliation_id: Option<Id>,
    ) -> Self {
        Self {
            id: Id::new(),
            alias,
            real_name,
            description,
            alignment,
            status,
            affiliation_id,
            image_url: None,
            external_id: None,
            timestamps: Timestamp::now(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_id(
        id: Id,
        alias: Alias,
        real_name: RealName,
        description: Option<String>,
        alignment: Alignment,
        status: Status,
        affiliation_id: Option<Id>,
        timestamps: Timestamp,
    ) -> Self {
        Self {
            id,
            alias,
            real_name,
            description,
            alignment,
            status,
            affiliation_id,
            image_url: None,
            external_id: None,
            timestamps,
        }
    }

    pub fn with_media(mut self, image_url: Option<String>, external_id: Option<String>) -> Self {
        self.image_url = image_url;
        self.external_id = external_id;
        self
    }

    pub fn update_image(&mut self, image_url: Option<String>) {
        self.image_url = image_url;
        self.timestamps.touch();
    }

    pub fn update_affiliation(&mut self, team_id: Option<Id>) {
        self.affiliation_id = team_id;
        self.timestamps.touch();
    }

    pub fn update_status(&mut self, status: Status) {
        self.status = status;
        self.timestamps.touch();
    }

    pub fn update_alignment(&mut self, alignment: Alignment) {
        self.alignment = alignment;
        self.timestamps.touch();
    }

    pub fn add_description(&mut self, description: Option<String>) {
        self.description = description;
        self.timestamps.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_character() -> Character {
        Character::new(
            Alias::new("Spider-Man").unwrap(),
            RealName::new("Peter Parker").unwrap(),
            Some("Your friendly neighborhood Spider-Man".to_string()),
            Alignment::Hero,
            Status::Active,
            None,
        )
    }

    #[test]
    fn test_character_new() {
        let character = make_character();
        assert_ne!(character.id, Id::nil());
        assert_eq!(character.alias.as_str(), "Spider-Man");
        assert_eq!(character.real_name.as_str(), "Peter Parker");
        assert_eq!(character.alignment, Alignment::Hero);
        assert_eq!(character.status, Status::Active);
        assert!(character.description.is_some());
        assert!(character.affiliation_id.is_none());
    }

    #[test]
    fn test_character_update_affiliation() {
        let mut character = make_character();
        let team_id = Id::new();
        character.update_affiliation(Some(team_id));
        assert_eq!(character.affiliation_id, Some(team_id));
    }

    #[test]
    fn test_character_update_status() {
        let mut character = make_character();
        character.update_status(Status::Retired);
        assert_eq!(character.status, Status::Retired);
    }

    #[test]
    fn test_character_update_alignment() {
        let mut character = make_character();
        character.update_alignment(Alignment::Villain);
        assert_eq!(character.alignment, Alignment::Villain);
    }

    #[test]
    fn test_character_media() {
        let character = make_character().with_media(
            Some("https://example.com/a.jpg".to_string()),
            Some("620".to_string()),
        );
        assert_eq!(
            character.image_url.as_deref(),
            Some("https://example.com/a.jpg")
        );
        assert_eq!(character.external_id.as_deref(), Some("620"));
        assert!(make_character().image_url.is_none());
    }

    #[test]
    fn test_character_add_description() {
        let mut character = make_character();
        character.add_description(Some("New description".to_string()));
        assert_eq!(character.description.as_deref(), Some("New description"));
    }

    #[test]
    fn test_character_add_description_none() {
        let mut character = make_character();
        character.add_description(None);
        assert!(character.description.is_none());
    }

    #[test]
    fn test_character_serde() {
        let character = make_character();
        let json = serde_json::to_string(&character).unwrap();
        let deserialized: Character = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.alias, character.alias);
        assert_eq!(deserialized.alignment, character.alignment);
    }
}
