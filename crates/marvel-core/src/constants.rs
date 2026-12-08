pub const MAX_PAGE_SIZE: u64 = 100;
pub const DEFAULT_PAGE_SIZE: u64 = 20;
pub const MAX_PAGE_SIZE_I32: i32 = 100;
pub const DEFAULT_PAGE_SIZE_I32: i32 = 20;
pub const TOKEN_EXPIRY_SECONDS: u64 = 3600;
pub const REFRESH_TOKEN_EXPIRY_SECONDS: u64 = 604800;

pub const MAX_ALIAS_LENGTH: usize = 100;
pub const MAX_REAL_NAME_LENGTH: usize = 100;
pub const MAX_TEAM_NAME_LENGTH: usize = 100;
pub const MAX_POWER_NAME_LENGTH: usize = 100;
pub const MAX_ROSTER_NAME_LENGTH: usize = 100;

pub const MIN_PASSWORD_LENGTH: usize = 8;
pub const MAX_PASSWORD_LENGTH: usize = 128;

pub const ARGON2_MEMORY_COST: u32 = 65536;
pub const ARGON2_TIME_COST: u32 = 3;
pub const ARGON2_PARALLELISM: u32 = 4;

pub const CACHE_TTL_SECONDS: u64 = 300;
pub const CACHE_MAX_CAPACITY: u64 = 10000;

pub const API_VERSION: &str = "v1";
pub const API_BASE: &str = "/api/v1";

pub const DEFAULT_SERVER_HOST: &str = "0.0.0.0";
pub const DEFAULT_SERVER_PORT: u16 = 8080;
pub const DEFAULT_SERVER_WORKERS: usize = 4;

pub const DEFAULT_DATABASE_POOL_SIZE: u32 = 10;
pub const DEFAULT_DATABASE_CONNECT_TIMEOUT: u64 = 30;

pub const DEFAULT_RATE_LIMIT_PER_MINUTE: u64 = 60;
pub const DEFAULT_RATE_LIMIT_BURST: u64 = 10;

pub const DEFAULT_LOG_LEVEL: &str = "info";
pub const DEFAULT_LOG_FORMAT: &str = "json";

pub const JWT_ALGORITHM: &str = "HS256";
pub const JWT_ISSUER: &str = "marvel-app";

pub const PQC_TOKEN_EXPIRY_SECONDS: u64 = 3600;
pub const PQC_REFRESH_TOKEN_EXPIRY_SECONDS: u64 = 604800;
pub const PQC_ALGORITHM_ML_DSA: &str = "ml-dsa";
pub const PQC_ALGORITHM_SLH_DSA: &str = "slh-dsa";

pub const ERROR_CODE_BAD_REQUEST: &str = "BAD_REQUEST";
pub const ERROR_CODE_NOT_FOUND: &str = "NOT_FOUND";
pub const ERROR_CODE_VALIDATION: &str = "VALIDATION_ERROR";
pub const ERROR_CODE_UNAUTHORIZED: &str = "UNAUTHORIZED";
pub const ERROR_CODE_FORBIDDEN: &str = "FORBIDDEN";
pub const ERROR_CODE_CONFLICT: &str = "CONFLICT";
pub const ERROR_CODE_RATE_LIMITED: &str = "RATE_LIMITED";
pub const ERROR_CODE_INTERNAL: &str = "INTERNAL_ERROR";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_size_constants() {
        assert_eq!(MAX_PAGE_SIZE, 100);
        assert_eq!(DEFAULT_PAGE_SIZE, 20);
    }

    #[test]
    fn test_password_constants() {
        assert_eq!(MIN_PASSWORD_LENGTH, 8);
        assert_eq!(MAX_PASSWORD_LENGTH, 128);
    }

    #[test]
    fn test_argon2_constants() {
        assert_eq!(ARGON2_MEMORY_COST, 65536);
        assert_eq!(ARGON2_TIME_COST, 3);
        assert_eq!(ARGON2_PARALLELISM, 4);
    }

    #[test]
    fn test_api_constants() {
        assert_eq!(API_VERSION, "v1");
        assert_eq!(API_BASE, "/api/v1");
    }

    #[test]
    fn test_pqc_constants() {
        assert_eq!(PQC_TOKEN_EXPIRY_SECONDS, 3600);
        assert_eq!(PQC_REFRESH_TOKEN_EXPIRY_SECONDS, 604800);
        assert_eq!(PQC_ALGORITHM_ML_DSA, "ml-dsa");
        assert_eq!(PQC_ALGORITHM_SLH_DSA, "slh-dsa");
    }

    #[test]
    fn test_error_code_constants() {
        assert_eq!(ERROR_CODE_NOT_FOUND, "NOT_FOUND");
        assert_eq!(ERROR_CODE_VALIDATION, "VALIDATION_ERROR");
        assert_eq!(ERROR_CODE_UNAUTHORIZED, "UNAUTHORIZED");
        assert_eq!(ERROR_CODE_FORBIDDEN, "FORBIDDEN");
        assert_eq!(ERROR_CODE_CONFLICT, "CONFLICT");
        assert_eq!(ERROR_CODE_RATE_LIMITED, "RATE_LIMITED");
        assert_eq!(ERROR_CODE_INTERNAL, "INTERNAL_ERROR");
    }
}
