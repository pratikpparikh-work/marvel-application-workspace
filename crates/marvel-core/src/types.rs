use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Id(pub Uuid);

impl Id {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn nil() -> Self {
        Self(Uuid::nil())
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }

    pub fn as_str(&self) -> String {
        self.0.as_simple().to_string()
    }
}

impl Default for Id {
    fn default() -> Self {
        Self::new()
    }
}

impl From<Uuid> for Id {
    fn from(uuid: Uuid) -> Self {
        Self(uuid)
    }
}

impl From<Id> for Uuid {
    fn from(id: Id) -> Self {
        id.0
    }
}

impl FromStr for Id {
    type Err = uuid::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(s).map(Self)
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timestamp {
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Timestamp {
    pub fn now() -> Self {
        let now = Utc::now();
        Self {
            created_at: now,
            updated_at: now,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

impl Default for Timestamp {
    fn default() -> Self {
        Self::now()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paginated<T> {
    pub data: Vec<T>,
    pub page: u64,
    pub limit: u64,
    pub total: u64,
}

impl<T> Paginated<T> {
    pub fn new(data: Vec<T>, page: u64, limit: u64, total: u64) -> Self {
        Self {
            data,
            page,
            limit,
            total,
        }
    }

    pub fn total_pages(&self) -> u64 {
        if self.limit == 0 {
            return 0;
        }
        self.total.div_ceil(self.limit)
    }

    pub fn has_next(&self) -> bool {
        self.page < self.total_pages()
    }

    pub fn has_prev(&self) -> bool {
        self.page > 1
    }

    pub fn map<U, F: Fn(T) -> U>(self, f: F) -> Paginated<U> {
        Paginated {
            data: self.data.into_iter().map(f).collect(),
            page: self.page,
            limit: self.limit,
            total: self.total,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    Presentation,
    Application,
    Data,
}

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Presentation => write!(f, "presentation"),
            Self::Application => write!(f, "application"),
            Self::Data => write!(f, "data"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_new() {
        let id = Id::new();
        assert_ne!(id, Id::nil());
    }

    #[test]
    fn test_id_from_uuid() {
        let uuid = Uuid::new_v4();
        let id = Id::from_uuid(uuid);
        assert_eq!(id.as_uuid(), uuid);
    }

    #[test]
    fn test_id_nil() {
        let id = Id::nil();
        assert_eq!(id.as_uuid(), Uuid::nil());
    }

    #[test]
    fn test_id_from_str() {
        let uuid = Uuid::new_v4();
        let id = Id::from_str(&uuid.to_string()).unwrap();
        assert_eq!(id.as_uuid(), uuid);
    }

    #[test]
    fn test_id_from_str_invalid() {
        let result = Id::from_str("not-a-uuid");
        assert!(result.is_err());
    }

    #[test]
    fn test_id_display() {
        let uuid = Uuid::new_v4();
        let id = Id::from_uuid(uuid);
        assert_eq!(id.to_string(), uuid.to_string());
    }

    #[test]
    fn test_id_default() {
        let id = Id::default();
        assert_ne!(id, Id::nil());
    }

    #[test]
    fn test_timestamp_now() {
        let ts = Timestamp::now();
        assert!(ts.created_at <= Utc::now());
        assert!(ts.updated_at <= Utc::now());
    }

    #[test]
    fn test_timestamp_touch() {
        let mut ts = Timestamp::now();
        let original = ts.updated_at;
        std::thread::sleep(std::time::Duration::from_millis(10));
        ts.touch();
        assert!(ts.updated_at > original);
    }

    #[test]
    fn test_timestamp_default() {
        let ts = Timestamp::default();
        assert!(ts.created_at <= Utc::now());
    }

    #[test]
    fn test_paginated_new() {
        let data = vec![1, 2, 3];
        let paginated: Paginated<i32> = Paginated::new(data, 1, 10, 150);
        assert_eq!(paginated.data, vec![1, 2, 3]);
        assert_eq!(paginated.page, 1);
        assert_eq!(paginated.limit, 10);
        assert_eq!(paginated.total, 150);
    }

    #[test]
    fn test_paginated_total_pages() {
        let paginated: Paginated<i32> = Paginated::new(vec![], 1, 10, 150);
        assert_eq!(paginated.total_pages(), 15);
    }

    #[test]
    fn test_paginated_total_pages_exact() {
        let paginated: Paginated<i32> = Paginated::new(vec![], 1, 10, 100);
        assert_eq!(paginated.total_pages(), 10);
    }

    #[test]
    fn test_paginated_has_next() {
        let paginated: Paginated<i32> = Paginated::new(vec![], 1, 10, 150);
        assert!(paginated.has_next());
        let last: Paginated<i32> = Paginated::new(vec![], 15, 10, 150);
        assert!(!last.has_next());
    }

    #[test]
    fn test_paginated_has_prev() {
        let paginated: Paginated<i32> = Paginated::new(vec![], 2, 10, 150);
        assert!(paginated.has_prev());
        let first: Paginated<i32> = Paginated::new(vec![], 1, 10, 150);
        assert!(!first.has_prev());
    }

    #[test]
    fn test_paginated_map() {
        let paginated: Paginated<i32> = Paginated::new(vec![1, 2, 3], 1, 10, 150);
        let mapped = paginated.map(|x| x * 2);
        assert_eq!(mapped.data, vec![2, 4, 6]);
        assert_eq!(mapped.total, 150);
    }

    #[test]
    fn test_layer_display() {
        assert_eq!(Layer::Presentation.to_string(), "presentation");
        assert_eq!(Layer::Application.to_string(), "application");
        assert_eq!(Layer::Data.to_string(), "data");
    }
}
