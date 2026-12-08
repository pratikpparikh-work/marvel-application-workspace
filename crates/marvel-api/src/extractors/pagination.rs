use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct PaginationParams {
    pub page: Option<u64>,
    pub limit: Option<u64>,
}

impl PaginationParams {
    pub fn page(&self) -> u64 {
        self.page.filter(|&p| p > 0).unwrap_or(1)
    }

    pub fn limit(&self) -> u64 {
        let limit = self.limit.filter(|&l| l > 0).unwrap_or(20);
        limit.min(100)
    }
}
