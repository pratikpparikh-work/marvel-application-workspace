use serde::{Deserialize, Serialize};

use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub user_id: Id,
    pub character_id: Id,
    pub created_at: Timestamp,
}

impl Favorite {
    pub fn new(user_id: Id, character_id: Id) -> Self {
        Self {
            user_id,
            character_id,
            created_at: Timestamp::now(),
        }
    }

    pub fn with_created_at(user_id: Id, character_id: Id, created_at: Timestamp) -> Self {
        Self {
            user_id,
            character_id,
            created_at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_favorite_new() {
        let user_id = Id::new();
        let character_id = Id::new();
        let favorite = Favorite::new(user_id, character_id);
        assert_eq!(favorite.user_id, user_id);
        assert_eq!(favorite.character_id, character_id);
    }

    #[test]
    fn test_favorite_serde() {
        let favorite = Favorite::new(Id::new(), Id::new());
        let json = serde_json::to_string(&favorite).unwrap();
        let deserialized: Favorite = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.user_id, favorite.user_id);
    }
}
