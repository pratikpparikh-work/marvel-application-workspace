use async_trait::async_trait;

use marvel_core::Id;

#[async_trait]
pub trait SessionStore: Send + Sync {
    async fn store_session(
        &self,
        token: &str,
        user_id: &Id,
        ttl_seconds: u64,
    ) -> Result<(), String>;
    async fn get_session(&self, token: &str) -> Option<Id>;
    async fn invalidate_session(&self, token: &str) -> Result<(), String>;
    async fn invalidate_all_user_sessions(&self, user_id: &Id) -> Result<(), String>;
}
