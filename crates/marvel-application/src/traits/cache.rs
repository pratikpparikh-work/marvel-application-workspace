use std::time::Duration;

use async_trait::async_trait;
use serde::de::DeserializeOwned;
use serde::Serialize;

#[async_trait]
pub trait Cache: Send + Sync {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T>;
    async fn set<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> Result<(), String>;
    async fn evict(&self, key: &str) -> Result<(), String>;
    async fn clear_pattern(&self, pattern: &str) -> Result<(), String>;
    async fn clear_all(&self) -> Result<(), String>;
}
