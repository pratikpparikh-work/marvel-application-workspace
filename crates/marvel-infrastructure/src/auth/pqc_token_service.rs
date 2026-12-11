use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};

use marvel_application::{TokenClaims, TokenService};
use marvel_core::{AppError, AppResult};

use crate::auth::pqc_keys::{PqcAlgorithm, PqcSigningKeys, verify_signature};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TokenHeader {
    alg: String,
    typ: String,
    kem: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PqcTokenClaims {
    sub: String,
    email: String,
    role: String,
    exp: usize,
    iat: usize,
    typ: String,
    #[serde(default)]
    jti: String,
}

pub struct PqcTokenService {
    signing_keys: PqcSigningKeys,
    verifying_key_bytes: Vec<u8>,
    kem_public_key_bytes: Option<Vec<u8>>,
    access_token_expiry: Duration,
    refresh_token_expiry: Duration,
}

impl PqcTokenService {
    pub fn new(
        signing_keys: PqcSigningKeys,
        access_token_expiry: Duration,
        refresh_token_expiry: Duration,
    ) -> AppResult<Self> {
        let verifying_key_bytes = signing_keys.verifying_key_bytes()?;
        let kem_public_key_bytes = signing_keys.kem_public_key_bytes();

        Ok(Self {
            signing_keys,
            verifying_key_bytes,
            kem_public_key_bytes,
            access_token_expiry,
            refresh_token_expiry,
        })
    }

    pub fn with_defaults(signing_keys: PqcSigningKeys) -> AppResult<Self> {
        Self::new(
            signing_keys,
            Duration::from_secs(marvel_core::constants::PQC_TOKEN_EXPIRY_SECONDS),
            Duration::from_secs(marvel_core::constants::PQC_REFRESH_TOKEN_EXPIRY_SECONDS),
        )
    }

    pub fn algorithm(&self) -> PqcAlgorithm {
        self.signing_keys.algorithm
    }

    pub fn verifying_key_bytes(&self) -> &[u8] {
        &self.verifying_key_bytes
    }

    pub fn kem_public_key_bytes(&self) -> Option<&[u8]> {
        self.kem_public_key_bytes.as_deref()
    }

    fn create_token(
        &self,
        user_id: &str,
        email: &str,
        role: &str,
        token_type: &str,
        expiry: Duration,
    ) -> AppResult<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::auth(format!("system time error: {}", e)))?
            .as_secs() as usize;

        let header = TokenHeader {
            alg: self.signing_keys.algorithm.algorithm_name().to_string(),
            typ: "pqc-token".to_string(),
            kem: self
                .kem_public_key_bytes
                .as_ref()
                .map(|_| "ML-KEM-768".to_string()),
        };

        let claims = PqcTokenClaims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            exp: now + expiry.as_secs() as usize,
            iat: now,
            typ: token_type.to_string(),
            jti: uuid::Uuid::new_v4().simple().to_string(),
        };

        let header_json = serde_json::to_string(&header)
            .map_err(|e| AppError::serialization(format!("failed to serialize header: {}", e)))?;
        let claims_json = serde_json::to_string(&claims)
            .map_err(|e| AppError::serialization(format!("failed to serialize claims: {}", e)))?;

        let header_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&header_json);
        let claims_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&claims_json);

        let signing_input = format!("{}.{}", header_b64, claims_b64);
        let signature = self
            .signing_keys
            .sign(signing_input.as_bytes())
            .map_err(|e| AppError::auth(format!("failed to sign token: {}", e)))?;

        let sig_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&signature);

        Ok(format!("{}.{}", signing_input, sig_b64))
    }

    fn validate_token(&self, token: &str, expected_type: &str) -> AppResult<TokenClaims> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(AppError::unauthorized("invalid token format"));
        }

        let header_b64 = parts[0];
        let claims_b64 = parts[1];
        let sig_b64 = parts[2];

        let signing_input = format!("{}.{}", header_b64, claims_b64);

        let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(sig_b64)
            .map_err(|e| AppError::unauthorized(format!("invalid signature encoding: {}", e)))?;

        verify_signature(
            self.signing_keys.algorithm,
            &self.verifying_key_bytes,
            signing_input.as_bytes(),
            &signature,
        )
        .map_err(|e| AppError::unauthorized(format!("signature verification failed: {}", e)))?;

        let claims_json = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(claims_b64)
            .map_err(|e| AppError::unauthorized(format!("invalid claims encoding: {}", e)))?;
        let claims: PqcTokenClaims = serde_json::from_slice(&claims_json)
            .map_err(|e| AppError::unauthorized(format!("invalid claims: {}", e)))?;

        if claims.typ != expected_type {
            return Err(AppError::unauthorized("invalid token type"));
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::auth(format!("system time error: {}", e)))?
            .as_secs() as usize;

        if claims.exp <= now {
            return Err(AppError::unauthorized("token has expired"));
        }

        Ok(TokenClaims {
            sub: claims.sub,
            email: claims.email,
            role: claims.role,
            token_type: claims.typ,
            exp: claims.exp,
            iat: claims.iat,
        })
    }
}

#[async_trait]
impl TokenService for PqcTokenService {
    fn generate_access_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String> {
        self.create_token(user_id, email, role, "access", self.access_token_expiry)
    }

    fn generate_refresh_token(&self, user_id: &str, email: &str, role: &str) -> AppResult<String> {
        self.create_token(user_id, email, role, "refresh", self.refresh_token_expiry)
    }

    fn validate_access_token(&self, token: &str) -> AppResult<TokenClaims> {
        self.validate_token(token, "access")
    }

    fn validate_refresh_token(&self, token: &str) -> AppResult<TokenClaims> {
        self.validate_token(token, "refresh")
    }

    fn revoke_token(&self, _token: &str) -> AppResult<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_header_serialization() {
        let header = TokenHeader {
            alg: "ML-DSA-44".to_string(),
            typ: "pqc-token".to_string(),
            kem: Some("ML-KEM-768".to_string()),
        };
        let json = serde_json::to_string(&header).unwrap();
        assert!(json.contains("ML-DSA-44"));
        assert!(json.contains("pqc-token"));
        assert!(json.contains("ML-KEM-768"));
    }

    #[test]
    fn test_token_header_no_kem() {
        let header = TokenHeader {
            alg: "ML-DSA-44".to_string(),
            typ: "pqc-token".to_string(),
            kem: None,
        };
        let json = serde_json::to_string(&header).unwrap();
        assert!(json.contains("null"));
    }

    #[test]
    fn test_pqc_token_service_ml_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        let token = service
            .generate_access_token("user-123", "user@example.com", "admin")
            .unwrap();

        let parts: Vec<&str> = token.split('.').collect();
        assert_eq!(parts.len(), 3);

        let claims = service.validate_access_token(&token).unwrap();
        assert_eq!(claims.sub, "user-123");
        assert_eq!(claims.email, "user@example.com");
        assert_eq!(claims.role, "admin");
        assert_eq!(claims.token_type, "access");
    }

    #[test]
    fn test_pqc_tokens_issued_together_are_unique() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();
        let a = service
            .generate_access_token("user-123", "user@example.com", "user")
            .unwrap();
        let b = service
            .generate_access_token("user-123", "user@example.com", "user")
            .unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn test_pqc_token_service_slh_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::SlhDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        let token = service
            .generate_refresh_token("user-456", "test@example.com", "user")
            .unwrap();

        let claims = service.validate_refresh_token(&token).unwrap();
        assert_eq!(claims.sub, "user-456");
        assert_eq!(claims.email, "test@example.com");
        assert_eq!(claims.role, "user");
        assert_eq!(claims.token_type, "refresh");
    }

    #[test]
    fn test_pqc_token_invalid_format() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        let result = service.validate_access_token("invalid.token");
        assert!(result.is_err());
    }

    #[test]
    fn test_pqc_token_wrong_type() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        let access_token = service
            .generate_access_token("user-123", "user@example.com", "admin")
            .unwrap();

        let result = service.validate_refresh_token(&access_token);
        assert!(result.is_err());
    }

    #[test]
    fn test_pqc_token_tampered_signature() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        let token = service
            .generate_access_token("user-123", "user@example.com", "admin")
            .unwrap();

        let parts: Vec<&str> = token.split('.').collect();
        let tampered = format!("{}.{}.AAAA", parts[0], parts[1]);

        let result = service.validate_access_token(&tampered);
        assert!(result.is_err());
    }

    #[test]
    fn test_pqc_token_with_kem() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, true).unwrap();
        let service = PqcTokenService::with_defaults(keys).unwrap();

        assert!(service.kem_public_key_bytes().is_some());

        let token = service
            .generate_access_token("user-123", "user@example.com", "admin")
            .unwrap();

        let header_b64 = token.split('.').next().unwrap();
        let header_json = String::from_utf8(
            base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(header_b64)
                .unwrap(),
        )
        .unwrap();
        assert!(header_json.contains("ML-KEM-768"));
    }
}
