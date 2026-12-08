use argon2::{
    Algorithm, Argon2, Params, PasswordHash, PasswordHasher as Argon2PasswordHasher,
    PasswordVerifier, Version,
};
use async_trait::async_trait;
use rand::Rng;

use marvel_application::PasswordHasher;
use marvel_core::{AppError, AppResult};

pub struct Argon2Hasher {
    hasher: Argon2<'static>,
}

impl Argon2Hasher {
    pub fn new(memory_cost: u32, time_cost: u32, parallelism: u32) -> AppResult<Self> {
        let params = Params::new(memory_cost, time_cost, parallelism, None)
            .map_err(|e| AppError::auth(format!("invalid argon2 params: {}", e)))?;

        let hasher = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        Ok(Self { hasher })
    }

    pub fn default_with() -> AppResult<Self> {
        Self::new(
            marvel_core::constants::ARGON2_MEMORY_COST,
            marvel_core::constants::ARGON2_TIME_COST,
            marvel_core::constants::ARGON2_PARALLELISM,
        )
    }
}

impl Default for Argon2Hasher {
    fn default() -> Self {
        Self::default_with().expect("default argon2 parameters should be valid")
    }
}

#[async_trait]
impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &str) -> AppResult<String> {
        let mut salt = [0u8; 16];
        rand::rng().fill_bytes(&mut salt);

        let hash = self
            .hasher
            .hash_password_with_salt(password.as_bytes(), &salt)
            .map_err(|e| AppError::auth(format!("failed to hash password: {}", e)))?;

        Ok(hash.to_string())
    }

    async fn verify(&self, password: &str, hash: &str) -> AppResult<bool> {
        let parsed = PasswordHash::new(hash)
            .map_err(|e| AppError::auth(format!("invalid password hash: {}", e)))?;

        Ok(self
            .hasher
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}
