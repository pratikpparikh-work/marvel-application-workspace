#[laravel::query]
#[derive(Debug, Default)]
pub struct CharacterListQuery {
    #[serde(default)]
    pub page: u64,
    #[default = 20]
    pub limit: u64,
    pub team_id: Option<String>,
    pub power_id: Option<String>,
    pub alignment: Option<String>,
    pub media_type: Option<String>,
    pub search: Option<String>,
}

impl CharacterListQuery {
    pub fn page(&self) -> u64 {
        if self.page > 0 { self.page } else { 1 }
    }

    pub fn limit(&self) -> u64 {
        let limit = if self.limit > 0 { self.limit } else { 20 };
        limit.min(100)
    }
}
