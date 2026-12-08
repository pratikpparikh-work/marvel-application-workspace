use serde::{Deserialize, Serialize};

use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomRoster {
    pub id: Id,
    pub user_id: Id,
    pub name: String,
    pub timestamps: Timestamp,
}

impl CustomRoster {
    pub fn new(user_id: Id, name: String) -> Self {
        Self {
            id: Id::new(),
            user_id,
            name,
            timestamps: Timestamp::now(),
        }
    }

    pub fn with_id(id: Id, user_id: Id, name: String, timestamps: Timestamp) -> Self {
        Self {
            id,
            user_id,
            name,
            timestamps,
        }
    }

    pub fn update_name(&mut self, name: String) {
        self.name = name;
        self.timestamps.touch();
    }

    pub fn add_character(&self, character_id: Id) -> RosterCharacter {
        RosterCharacter::new(self.id, character_id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RosterCharacter {
    pub roster_id: Id,
    pub character_id: Id,
}

impl RosterCharacter {
    pub fn new(roster_id: Id, character_id: Id) -> Self {
        Self {
            roster_id,
            character_id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roster_new() {
        let user_id = Id::new();
        let roster = CustomRoster::new(user_id, "My Team".to_string());
        assert_ne!(roster.id, Id::nil());
        assert_eq!(roster.user_id, user_id);
        assert_eq!(roster.name, "My Team");
    }

    #[test]
    fn test_roster_update_name() {
        let mut roster = CustomRoster::new(Id::new(), "Old Name".to_string());
        roster.update_name("New Name".to_string());
        assert_eq!(roster.name, "New Name");
    }

    #[test]
    fn test_roster_add_character() {
        let roster = CustomRoster::new(Id::new(), "Team".to_string());
        let char_id = Id::new();
        let rc = roster.add_character(char_id);
        assert_eq!(rc.roster_id, roster.id);
        assert_eq!(rc.character_id, char_id);
    }

    #[test]
    fn test_roster_character_new() {
        let roster_id = Id::new();
        let char_id = Id::new();
        let rc = RosterCharacter::new(roster_id, char_id);
        assert_eq!(rc.roster_id, roster_id);
        assert_eq!(rc.character_id, char_id);
    }

    #[test]
    fn test_roster_serde() {
        let roster = CustomRoster::new(Id::new(), "Team".to_string());
        let json = serde_json::to_string(&roster).unwrap();
        let deserialized: CustomRoster = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, roster.name);
    }
}
