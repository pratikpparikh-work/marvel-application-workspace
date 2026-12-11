use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use dashmap::DashMap;
use serde::Serialize;
use serde::de::DeserializeOwned;

use marvel_application::Cache;

pub struct DashMapCache {
    inner: Arc<DashMap<String, (String, std::time::Instant)>>,
    #[allow(dead_code)]
    default_ttl: Duration,
}

impl DashMapCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            inner: Arc::new(DashMap::new()),
            default_ttl: ttl,
        }
    }

    pub fn with_default_ttl() -> Self {
        Self::new(Duration::from_secs(300))
    }

    fn is_expired(entry: &(String, std::time::Instant), now: std::time::Instant) -> bool {
        now.duration_since(entry.1) > Duration::from_secs(300)
    }
}

#[async_trait]
impl Cache for DashMapCache {
    async fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let now = std::time::Instant::now();
        if let Some(entry) = self.inner.get(key) {
            if !Self::is_expired(&entry, now) {
                return serde_json::from_str(&entry.0).ok();
            }
            self.inner.remove(key);
        }
        None
    }

    async fn set<T: Serialize + Sync>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> Result<(), String> {
        let serialized = serde_json::to_string(value).map_err(|e| e.to_string())?;
        let now = std::time::Instant::now();
        self.inner.insert(key.to_string(), (serialized, now + ttl));
        Ok(())
    }

    async fn evict(&self, key: &str) -> Result<(), String> {
        self.inner.remove(key);
        Ok(())
    }

    async fn clear_pattern(&self, pattern: &str) -> Result<(), String> {
        let keys: Vec<String> = self
            .inner
            .iter()
            .map(|entry| entry.key().clone())
            .filter(|k| k.contains(pattern))
            .collect();
        for key in keys {
            self.inner.remove(&key);
        }
        Ok(())
    }

    async fn clear_all(&self) -> Result<(), String> {
        self.inner.clear();
        Ok(())
    }
}
