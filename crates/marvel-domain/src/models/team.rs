use serde::{Deserialize, Serialize};

use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: Id,
    pub name: String,
    pub description: Option<String>,
    pub timestamps: Timestamp,
}

impl Team {
    pub fn new(name: String, description: Option<String>) -> Self {
        Self {
            id: Id::new(),
            name,
            description,
            timestamps: Timestamp::now(),
        }
    }

    pub fn with_id(
        id: Id,
        name: String,
        description: Option<String>,
        timestamps: Timestamp,
    ) -> Self {
        Self {
            id,
            name,
            description,
            timestamps,
        }
    }

    pub fn update_name(&mut self, name: String) {
        self.name = name;
        self.timestamps.touch();
    }

    pub fn update_description(&mut self, description: Option<String>) {
        self.description = description;
        self.timestamps.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_team() -> Team {
        Team::new(
            "Avengers".to_string(),
            Some("Earth's mightiest heroes".to_string()),
        )
    }

    #[test]
    fn test_team_new() {
        let team = make_team();
        assert_ne!(team.id, Id::nil());
        assert_eq!(team.name, "Avengers");
        assert!(team.description.is_some());
    }

    #[test]
    fn test_team_update_name() {
        let mut team = make_team();
        team.update_name("Thunderbolts".to_string());
        assert_eq!(team.name, "Thunderbolts");
    }

    #[test]
    fn test_team_update_description() {
        let mut team = make_team();
        team.update_description(None);
        assert!(team.description.is_none());
    }

    #[test]
    fn test_team_serde() {
        let team = make_team();
        let json = serde_json::to_string(&team).unwrap();
        let deserialized: Team = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, team.name);
    }
}
