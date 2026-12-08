use serde::{Deserialize, Serialize};

use marvel_core::Id;
use marvel_domain::enums::{Alignment, MediaType};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CharacterFilter {
    pub team_id: Option<Id>,
    pub power_id: Option<Id>,
    pub alignment: Option<Alignment>,
    pub media_type: Option<MediaType>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterQuery {
    pub page: u64,
    pub limit: u64,
    pub filter: CharacterFilter,
}

impl Default for CharacterQuery {
    fn default() -> Self {
        Self {
            page: 1,
            limit: 20,
            filter: CharacterFilter::default(),
        }
    }
}

impl CharacterQuery {
    pub fn new(page: u64, limit: u64) -> Self {
        Self {
            page,
            limit,
            filter: CharacterFilter::default(),
        }
    }

    pub fn with_filter(mut self, filter: CharacterFilter) -> Self {
        self.filter = filter;
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamQuery {
    pub page: u64,
    pub limit: u64,
    pub search: Option<String>,
}

impl Default for TeamQuery {
    fn default() -> Self {
        Self {
            page: 1,
            limit: 20,
            search: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerQuery {
    pub page: u64,
    pub limit: u64,
    pub category: Option<String>,
    pub search: Option<String>,
}

impl Default for PowerQuery {
    fn default() -> Self {
        Self {
            page: 1,
            limit: 20,
            category: None,
            search: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceQuery {
    pub page: u64,
    pub limit: u64,
    pub media_type: Option<MediaType>,
}

impl Default for AppearanceQuery {
    fn default() -> Self {
        Self {
            page: 1,
            limit: 20,
            media_type: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RosterQuery {
    pub page: u64,
    pub limit: u64,
}

impl Default for RosterQuery {
    fn default() -> Self {
        Self { page: 1, limit: 20 }
    }
}
