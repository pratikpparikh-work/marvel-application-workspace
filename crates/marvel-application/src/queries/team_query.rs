use serde::{Deserialize, Serialize};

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
