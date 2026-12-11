use base64::Engine;
use ml_dsa::{
    Generate, KeyExport, Keypair, MlDsa44, SignatureEncoding, Signer,
    SigningKey as MlDsaSigningKey, Verifier,
};
use ml_kem::{MlKem768, kem::Kem};
use slh_dsa::{Shake128f, SigningKey as SlhDsaSigningKey, signature::RandomizedSigner};

use marvel_core::{AppError, AppResult};

pub fn decode_pem_key(pem: &str) -> AppResult<Vec<u8>> {
    let pem = pem.trim();
    let start = pem
        .find("-----BEGIN")
        .ok_or_else(|| AppError::auth("invalid PEM: missing BEGIN header"))?;
    let end = pem
        .find("-----END")
        .ok_or_else(|| AppError::auth("invalid PEM: missing END header"))?;
    let base64_content: String = pem[start..end]
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect::<String>()
        .replace(['\n', '\r'], "");
    base64::engine::general_purpose::STANDARD
        .decode(&base64_content)
        .map_err(|e| AppError::auth(format!("failed to decode PEM base64: {}", e)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqcAlgorithm {
    MlDsa,
    SlhDsa,
}

impl PqcAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            PqcAlgorithm::MlDsa => "ml-dsa",
            PqcAlgorithm::SlhDsa => "slh-dsa",
        }
    }

    pub fn algorithm_name(&self) -> &'static str {
        match self {
            PqcAlgorithm::MlDsa => "ML-DSA-44",
            PqcAlgorithm::SlhDsa => "SLH-DSA-SHAKE-128f",
        }
    }
}

impl std::str::FromStr for PqcAlgorithm {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_lowercase().as_str() {
            "slh-dsa" | "slh_dsa" => PqcAlgorithm::SlhDsa,
            _ => PqcAlgorithm::MlDsa,
        })
    }
}

#[derive(Debug, Clone)]
pub struct PqcSigningKeys {
    pub algorithm: PqcAlgorithm,
    pub ml_dsa_signing_key: Option<MlDsaSigningKey<MlDsa44>>,
    pub slh_dsa_signing_key: Option<SlhDsaSigningKey<Shake128f>>,
    pub ml_kem_decapsulation_key: Option<ml_kem::DecapsulationKey<MlKem768>>,
}

impl PqcSigningKeys {
    pub fn generate(algorithm: PqcAlgorithm, use_kem: bool) -> AppResult<Self> {
        let ml_dsa_signing_key = if algorithm == PqcAlgorithm::MlDsa {
            Some(MlDsaSigningKey::<MlDsa44>::generate())
        } else {
            None
        };

        let slh_dsa_signing_key = if algorithm == PqcAlgorithm::SlhDsa {
            let mut rng = rand::rng();
            Some(SlhDsaSigningKey::<Shake128f>::new(&mut rng))
        } else {
            None
        };

        let ml_kem_decapsulation_key = if use_kem {
            let (dk, _) = MlKem768::generate_keypair();
            Some(dk)
        } else {
            None
        };

        Ok(Self {
            algorithm,
            ml_dsa_signing_key,
            slh_dsa_signing_key,
            ml_kem_decapsulation_key,
        })
    }

    pub fn from_bytes(
        algorithm: PqcAlgorithm,
        signing_key_bytes: &[u8],
        kem_key_bytes: Option<&[u8]>,
    ) -> AppResult<Self> {
        let ml_dsa_signing_key = if algorithm == PqcAlgorithm::MlDsa {
            let seed = ml_dsa::Seed::try_from(signing_key_bytes)
                .map_err(|_| AppError::auth("invalid ML-DSA signing key: expected 32 bytes"))?;
            Some(MlDsaSigningKey::<MlDsa44>::from_seed(&seed))
        } else {
            None
        };

        let slh_dsa_signing_key = if algorithm == PqcAlgorithm::SlhDsa {
            Some(
                SlhDsaSigningKey::<Shake128f>::try_from(signing_key_bytes)
                    .map_err(|e| AppError::auth(format!("invalid SLH-DSA signing key: {}", e)))?,
            )
        } else {
            None
        };

        let ml_kem_decapsulation_key = if let Some(kem_bytes) = kem_key_bytes {
            let seed = ml_kem::Seed::try_from(kem_bytes).map_err(|_| {
                AppError::auth("invalid ML-KEM decapsulation key: expected 64 bytes")
            })?;
            Some(ml_kem::DecapsulationKey::<MlKem768>::from_seed(seed))
        } else {
            None
        };

        Ok(Self {
            algorithm,
            ml_dsa_signing_key,
            slh_dsa_signing_key,
            ml_kem_decapsulation_key,
        })
    }

    pub fn verifying_key_bytes(&self) -> AppResult<Vec<u8>> {
        match self.algorithm {
            PqcAlgorithm::MlDsa => {
                let sk = self
                    .ml_dsa_signing_key
                    .as_ref()
                    .ok_or_else(|| AppError::auth("ML-DSA signing key not available"))?;
                let vk = sk.verifying_key();
                Ok(vk.to_bytes().to_vec())
            }
            PqcAlgorithm::SlhDsa => {
                let sk = self
                    .slh_dsa_signing_key
                    .as_ref()
                    .ok_or_else(|| AppError::auth("SLH-DSA signing key not available"))?;
                let vk = sk.verifying_key();
                Ok(vk.to_bytes().to_vec())
            }
        }
    }

    pub fn kem_public_key_bytes(&self) -> Option<Vec<u8>> {
        self.ml_kem_decapsulation_key
            .as_ref()
            .map(|dk| dk.encapsulation_key().to_bytes().to_vec())
    }

    pub fn sign(&self, message: &[u8]) -> AppResult<Vec<u8>> {
        match self.algorithm {
            PqcAlgorithm::MlDsa => {
                let sk = self
                    .ml_dsa_signing_key
                    .as_ref()
                    .ok_or_else(|| AppError::auth("ML-DSA signing key not available"))?;
                let sig = sk.sign(message);
                Ok(sig.to_bytes().to_vec())
            }
            PqcAlgorithm::SlhDsa => {
                let sk = self
                    .slh_dsa_signing_key
                    .as_ref()
                    .ok_or_else(|| AppError::auth("SLH-DSA signing key not available"))?;
                let mut rng = rand::rng();
                let sig = sk.sign_with_rng(&mut rng, message);
                Ok(sig.to_bytes().to_vec())
            }
        }
    }
}

pub fn verify_signature(
    algorithm: PqcAlgorithm,
    verifying_key_bytes: &[u8],
    message: &[u8],
    signature: &[u8],
) -> AppResult<()> {
    match algorithm {
        PqcAlgorithm::MlDsa => {
            let enc = ml_dsa::EncodedVerifyingKey::<MlDsa44>::try_from(verifying_key_bytes)
                .map_err(|e| AppError::auth(format!("invalid ML-DSA verifying key: {}", e)))?;
            let vk = ml_dsa::VerifyingKey::<MlDsa44>::decode(&enc);
            let sig = ml_dsa::Signature::<MlDsa44>::try_from(signature)
                .map_err(|e| AppError::auth(format!("invalid ML-DSA signature: {}", e)))?;
            vk.verify(message, &sig).map_err(|e| {
                AppError::auth(format!("ML-DSA signature verification failed: {}", e))
            })?;
            Ok(())
        }
        PqcAlgorithm::SlhDsa => {
            let vk = slh_dsa::VerifyingKey::<Shake128f>::try_from(verifying_key_bytes)
                .map_err(|e| AppError::auth(format!("invalid SLH-DSA verifying key: {}", e)))?;
            let sig = slh_dsa::Signature::<Shake128f>::try_from(signature)
                .map_err(|e| AppError::auth(format!("invalid SLH-DSA signature: {}", e)))?;
            vk.verify(message, &sig).map_err(|e| {
                AppError::auth(format!("SLH-DSA signature verification failed: {}", e))
            })?;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_pqc_algorithm_from_str() {
        assert_eq!(
            PqcAlgorithm::from_str("ml-dsa").unwrap(),
            PqcAlgorithm::MlDsa
        );
        assert_eq!(
            PqcAlgorithm::from_str("ML-DSA").unwrap(),
            PqcAlgorithm::MlDsa
        );
        assert_eq!(
            PqcAlgorithm::from_str("slh-dsa").unwrap(),
            PqcAlgorithm::SlhDsa
        );
        assert_eq!(
            PqcAlgorithm::from_str("SLH_DSA").unwrap(),
            PqcAlgorithm::SlhDsa
        );
        assert_eq!(
            PqcAlgorithm::from_str("unknown").unwrap(),
            PqcAlgorithm::MlDsa
        );
    }

    #[test]
    fn test_pqc_algorithm_as_str() {
        assert_eq!(PqcAlgorithm::MlDsa.as_str(), "ml-dsa");
        assert_eq!(PqcAlgorithm::SlhDsa.as_str(), "slh-dsa");
    }

    #[test]
    fn test_pqc_algorithm_name() {
        assert_eq!(PqcAlgorithm::MlDsa.algorithm_name(), "ML-DSA-44");
        assert_eq!(PqcAlgorithm::SlhDsa.algorithm_name(), "SLH-DSA-SHAKE-128f");
    }

    #[test]
    fn test_pqc_keys_generate_ml_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        assert!(keys.ml_dsa_signing_key.is_some());
        assert!(keys.slh_dsa_signing_key.is_none());
        assert!(keys.ml_kem_decapsulation_key.is_none());
    }

    #[test]
    fn test_pqc_keys_generate_slh_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::SlhDsa, false).unwrap();
        assert!(keys.ml_dsa_signing_key.is_none());
        assert!(keys.slh_dsa_signing_key.is_some());
        assert!(keys.ml_kem_decapsulation_key.is_none());
    }

    #[test]
    fn test_pqc_keys_generate_with_kem() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, true).unwrap();
        assert!(keys.ml_kem_decapsulation_key.is_some());
    }

    #[test]
    fn test_pqc_sign_verify_ml_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let vk_bytes = keys.verifying_key_bytes().unwrap();

        let message = b"test message";
        let signature = keys.sign(message).unwrap();

        assert!(verify_signature(PqcAlgorithm::MlDsa, &vk_bytes, message, &signature).is_ok());
    }

    #[test]
    fn test_pqc_sign_verify_slh_dsa() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::SlhDsa, false).unwrap();
        let vk_bytes = keys.verifying_key_bytes().unwrap();

        let message = b"test message";
        let signature = keys.sign(message).unwrap();

        assert!(verify_signature(PqcAlgorithm::SlhDsa, &vk_bytes, message, &signature).is_ok());
    }

    #[test]
    fn test_pqc_sign_verify_wrong_message() {
        let keys = PqcSigningKeys::generate(PqcAlgorithm::MlDsa, false).unwrap();
        let vk_bytes = keys.verifying_key_bytes().unwrap();

        let signature = keys.sign(b"message 1").unwrap();
        let result = verify_signature(PqcAlgorithm::MlDsa, &vk_bytes, b"message 2", &signature);
        assert!(result.is_err());
    }
}
