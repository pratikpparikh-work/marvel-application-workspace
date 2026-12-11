use std::time::Duration;

use async_trait::async_trait;
use moka::future::Cache as MokaCacheInner;
use serde::Serialize;
use serde::de::DeserializeOwned;

use marvel_application::Cache;

pub struct MokaCache {
    cache: MokaCacheInner<String, String>,
    #[allow(dead_code)]
    default_ttl: Duration,
}

impl MokaCache {
    pub fn new(max_capacity: u64, ttl: Duration) -> Self {
        let cache = MokaCacheInner::builder()
            .max_capacity(max_capacity)
            .time_to_live(ttl)
            .build();
        Self {
            cache,
            default_ttl: ttl,
        }
    }

    pub fn with_default_ttl(max_capacity: u64) -> Self {
        Self::new(max_capacity, Duration::from_secs(300))
    }
}

#[async_trait]
impl Cache for MokaCache {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let value = self.cache.get(key).await?;
        serde_json::from_str(&value).ok()
    }

    async fn set<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
        _ttl: Duration,
    ) -> Result<(), String> {
        let serialized = serde_json::to_string(value).map_err(|e| e.to_string())?;
        self.cache.insert(key.to_string(), serialized).await;
        Ok(())
    }

    async fn evict(&self, key: &str) -> Result<(), String> {
        self.cache.remove(key).await;
        Ok(())
    }

    async fn clear_pattern(&self, pattern: &str) -> Result<(), String> {
        let keys: Vec<String> = self
            .cache
            .iter()
            .map(|(k, _)| k.as_str().to_string())
            .filter(|k| k.contains(pattern))
            .collect();
        for key in keys {
            self.cache.remove(&key).await;
        }
        Ok(())
    }

    async fn clear_all(&self) -> Result<(), String> {
        self.cache.invalidate_all();
        Ok(())
    }
}
