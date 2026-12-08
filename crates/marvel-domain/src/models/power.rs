use serde::{Deserialize, Serialize};

use crate::enums::PowerCategory;
use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Power {
    pub id: Id,
    pub name: String,
    pub description: Option<String>,
    pub category: PowerCategory,
    pub timestamps: Timestamp,
}

impl Power {
    pub fn new(name: String, description: Option<String>, category: PowerCategory) -> Self {
        Self {
            id: Id::new(),
            name,
            description,
            category,
            timestamps: Timestamp::now(),
        }
    }

    pub fn with_id(
        id: Id,
        name: String,
        description: Option<String>,
        category: PowerCategory,
        timestamps: Timestamp,
    ) -> Self {
        Self {
            id,
            name,
            description,
            category,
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

    pub fn update_category(&mut self, category: PowerCategory) {
        self.category = category;
        self.timestamps.touch();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_power() -> Power {
        Power::new(
            "Super Strength".to_string(),
            Some("Ability to lift massive weights".to_string()),
            PowerCategory::Physical,
        )
    }

    #[test]
    fn test_power_new() {
        let power = make_power();
        assert_ne!(power.id, Id::nil());
        assert_eq!(power.name, "Super Strength");
        assert_eq!(power.category, PowerCategory::Physical);
    }

    #[test]
    fn test_power_update_name() {
        let mut power = make_power();
        power.update_name("Flight".to_string());
        assert_eq!(power.name, "Flight");
    }

    #[test]
    fn test_power_update_category() {
        let mut power = make_power();
        power.update_category(PowerCategory::Energy);
        assert_eq!(power.category, PowerCategory::Energy);
    }

    #[test]
    fn test_power_serde() {
        let power = make_power();
        let json = serde_json::to_string(&power).unwrap();
        let deserialized: Power = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.name, power.name);
    }
}
