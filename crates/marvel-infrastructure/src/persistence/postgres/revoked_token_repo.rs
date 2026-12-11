use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use laravel::db::{col, values};
use sha2::{Digest, Sha256};

use marvel_application::{RepositoryError, RevokedTokenRepository};

#[derive(Default)]
pub struct PostgresRevokedTokenRepository;

impl PostgresRevokedTokenRepository {
    pub fn new() -> Self {
        Self
    }
}

pub fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}

fn db_err(e: impl std::fmt::Display) -> RepositoryError {
    RepositoryError::Database(e.to_string())
}

#[async_trait]
impl RevokedTokenRepository for PostgresRevokedTokenRepository {
    async fn revoke(&self, token: &str, expires_at: i64) -> Result<(), RepositoryError> {
        let conn = laravel::db::connection("default").map_err(db_err)?;
        conn.table("revoked_tokens")
            .filter(col("expires_at").lt(now_secs()))
            .delete()
            .await
            .map_err(db_err)?;
        conn.table("revoked_tokens")
            .upsert(
                values! {
                    token_hash: token_hash(token),
                    expires_at: expires_at,
                },
                ["token_hash"],
                values! {
                    expires_at: expires_at,
                },
            )
            .await
            .map_err(db_err)?;
        Ok(())
    }

    async fn is_revoked(&self, token: &str) -> Result<bool, RepositoryError> {
        laravel::db::connection("default")
            .map_err(db_err)?
            .table("revoked_tokens")
            .filter(col("token_hash").eq(token_hash(token)))
            .exists()
            .await
            .map_err(db_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_hash_is_stable_hex() {
        let h = token_hash("abc");
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_ne!(token_hash("abd"), h);
    }
}
