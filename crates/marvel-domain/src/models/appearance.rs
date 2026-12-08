use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::enums::MediaType;
use marvel_core::{Id, Timestamp};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Appearance {
    pub id: Id,
    pub character_id: Id,
    pub title: String,
    pub media_type: MediaType,
    pub release_date: Option<NaiveDate>,
    pub created_at: Timestamp,
}

impl Appearance {
    pub fn new(
        character_id: Id,
        title: String,
        media_type: MediaType,
        release_date: Option<NaiveDate>,
    ) -> Self {
        Self {
            id: Id::new(),
            character_id,
            title,
            media_type,
            release_date,
            created_at: Timestamp::now(),
        }
    }

    pub fn with_id(
        id: Id,
        character_id: Id,
        title: String,
        media_type: MediaType,
        release_date: Option<NaiveDate>,
        created_at: Timestamp,
    ) -> Self {
        Self {
            id,
            character_id,
            title,
            media_type,
            release_date,
            created_at,
        }
    }

    pub fn update_title(&mut self, title: String) {
        self.title = title;
    }

    pub fn update_media_type(&mut self, media_type: MediaType) {
        self.media_type = media_type;
    }

    pub fn update_release_date(&mut self, release_date: Option<NaiveDate>) {
        self.release_date = release_date;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_appearance() -> Appearance {
        Appearance::new(
            Id::new(),
            "Spider-Man: No Way Home".to_string(),
            MediaType::Film,
            Some(NaiveDate::from_ymd_opt(2021, 12, 17).unwrap()),
        )
    }

    #[test]
    fn test_appearance_new() {
        let appearance = make_appearance();
        assert_ne!(appearance.id, Id::nil());
        assert_eq!(appearance.title, "Spider-Man: No Way Home");
        assert_eq!(appearance.media_type, MediaType::Film);
        assert!(appearance.release_date.is_some());
    }

    #[test]
    fn test_appearance_update_title() {
        let mut appearance = make_appearance();
        appearance.update_title("Spider-Man: Homecoming".to_string());
        assert_eq!(appearance.title, "Spider-Man: Homecoming");
    }

    #[test]
    fn test_appearance_update_media_type() {
        let mut appearance = make_appearance();
        appearance.update_media_type(MediaType::Tv);
        assert_eq!(appearance.media_type, MediaType::Tv);
    }

    #[test]
    fn test_appearance_serde() {
        let appearance = make_appearance();
        let json = serde_json::to_string(&appearance).unwrap();
        let deserialized: Appearance = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.title, appearance.title);
    }
}
