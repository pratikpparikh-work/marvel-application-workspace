# Authentication & Authorization

This document describes the authentication and authorization design of the Marvel Character Manager.

## Overview

The application uses **PQC (Post-Quantum Cryptography) tokens** for authentication and **role-based access control** for authorization. Passwords are hashed using **Argon2id**.

## Authentication Flow

```
1. User registers or logs in
   ↓
2. Server validates credentials (Argon2id password verification)
   ↓
3. Server generates PQC access token (1 hour expiry)
4. Server generates PQC refresh token (7 day expiry)
   ↓
5. Client stores tokens
   ↓
6. Client sends access token in Authorization header for subsequent requests
   ↓
7. Server validates token signature and expiration on each request,
   and rejects tokens whose hash is in revoked_tokens
   ↓
8. When access token expires, client uses refresh token to get new access token
   (a revoked refresh token is rejected)
   ↓
9. On logout, the access token (and the refresh token, if sent) is revoked
```

Registration always creates a `user`-role account; the request has no role field.

## Password Hashing

### Algorithm

- **Argon2id** (hybrid mode: Argon2i + Argon2d)
- **Version**: V0x13 (argon2 v1.3)

### Parameters

| Parameter | Default Value | Description |
|-----------|---------------|-------------|
| Memory cost | 65,536 KB (64 MB) | Memory required for hashing |
| Time cost | 3 | Number of iterations |
| Parallelism | 4 | Number of threads |

### Salt

- 16-byte random salt generated for each password
- Uses `rand::rng().fill_bytes()` for cryptographically secure random generation

### Storage Format

Passwords are stored as Argon2id encoded strings:

```
$argon2id$v=19$m=65536,t=3,p=4$<base64-salt>$<base64-hash>
```

### Password Requirements

- Minimum 8 characters
- Maximum 128 characters
- Must contain at least one uppercase letter (A-Z)
- Must contain at least one lowercase letter (a-z)
- Must contain at least one digit (0-9)

## PQC Token Implementation

### Library

`ml-dsa` (ML-DSA-44), `slh-dsa` (SLH-DSA-SHAKE-128f), and `ml-kem` (ML-KEM-768) crates for post-quantum cryptography. `jsonwebtoken` crate is retained for compatibility but not actively used for token generation.

### Algorithms

| Component | Algorithm | Library |
|-----------|-----------|---------|
| Signing | ML-DSA-44 (default) or SLH-DSA-SHAKE-128f | `ml-dsa`, `slh-dsa` |
| Key Encapsulation (optional) | ML-KEM-768 | `ml-kem` |

### Token Structure

PQC tokens use a three-part format: `header.payload.signature`

**Header**:
```json
{
  "alg": "ML-DSA-44",
  "typ": "pqc-token",
  "kem": "ML-KEM-768"
}
```

**Claims**:
```json
{
  "sub": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "role": "admin",
  "exp": 1704067200,
  "iat": 1704063600,
  "typ": "access"
}
```

### Claims

| Claim | Type | Description |
|-------|------|-------------|
| `sub` | string (UUID) | Subject — user ID |
| `email` | string | User email |
| `role` | string | User role |
| `exp` | integer | Expiration timestamp (Unix) |
| `iat` | integer | Issued-at timestamp (Unix) |
| `typ` | string | Token type: "access" or "refresh" |

### Token Types

| Type | Purpose | Expiry |
|------|---------|--------|
| Access | API authentication | 1 hour (3,600 seconds) |
| Refresh | Obtain new access tokens | 7 days (604,800 seconds) |

### Token Validation

The server validates:
1. **Signature**: Token is signed with the correct PQC signing key (ML-DSA-44 or SLH-DSA-SHAKE-128f)
2. **Expiration**: `exp` claim is in the future
3. **Token type**: `typ` claim matches expected type ("access" or "refresh")

### Token Verification Errors

| Error | HTTP Status | Description |
|-------|-------------|-------------|
| Invalid signature | 401 | PQC signature verification failed |
| Token expired | 401 | `exp` claim is in the past |
| Invalid token format | 401 | Token is malformed or not 3 parts |
| Invalid token type | 401 | `typ` claim doesn't match expected type |

## Key Management

### Key Generation

PQC signing keys are generated at startup if not configured. The algorithm is configurable:
- **ML-DSA-44** (default): NIST FIPS 204 standard, 32-byte seed
- **SLH-DSA-SHAKE-128f**: NIST FIPS 205 standard, 32-byte seed + 32-byte PRF + 32-byte public key

### Key Configuration

Keys can be provided via configuration:

1. `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` — PEM-encoded private signing key
2. `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` — PEM-encoded public verifying key (optional, for verification)
3. `MARVEL_AUTH__PQC_KEM_PRIVATE_KEY` — PEM-encoded ML-KEM-768 decapsulation key (optional)
4. `MARVEL_AUTH__PQC_KEM_PUBLIC_KEY` — PEM-encoded ML-KEM-768 encapsulation key (optional)

If no keys are configured, the server generates new keys at startup (keys are ephemeral and lost on restart).

### Key Serialization

- ML-DSA signing keys are serialized as 32-byte seeds
- SLH-DSA signing keys are serialized as raw byte arrays
- ML-KEM decapsulation keys are serialized as 64-byte seeds

## Authorization

### Roles

| Role | Description | Default |
|------|-------------|---------|
| `user` | Standard user access | Yes (default for new users) |
| `moderator` | Elevated access | No |
| `admin` | Full access to all functionality | No |

### Role Check Methods

```rust
// Check if admin
role == "admin"

// Check if moderator or above
role == "admin" || role == "moderator"
```

### Current Authorization Model

> **Note**: The current implementation does not enforce role-based access control at the handler level. All authenticated users have access to all endpoints. The `AuthUser` extractor provides role information, but handlers do not currently check roles. This is a known limitation and is planned for future enhancement.

### AuthUser Extractor

The `AuthUser` struct is extracted from the request depot:

```rust
pub struct AuthUser {
    pub id: Id,           // User UUID
    pub email: String,    // User email
    pub role: String,     // User role
}
```

Methods:
- `is_admin()` — Returns true if role is "admin"
- `is_moderator_or_above()` — Returns true if role is "admin" or "moderator"

## Middleware

### AuthMiddleware

Located at `crates/marvel-api/src/middleware/auth.rs`.

**Behavior**:
1. Extracts `Authorization` header
2. Validates format: `Bearer <token>`
3. Calls `auth_service.verify_token(token)`
4. On success: inserts an `AuthUser { id, email, role }` into the request extensions (handlers read it through the `AuthUser` extractor)
5. On failure: logs `rejected bearer token` at `warn` with the reason and returns 401 Unauthorized

**Applied to**: The protected route group, which is every route except health, register, login, refresh and logout. Logout reads the bearer token itself and returns 401 without one.

Implemented as a Laravel-Rust middleware function (`#[laravel::http::middleware]`) that receives `Inject<AppState>`.

## PQC Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `MARVEL_AUTH__PQC_ALGORITHM` | `ml-dsa` | Signing algorithm: "ml-dsa" or "slh-dsa" |
| `MARVEL_AUTH__PQC_USE_KEM` | `false` | Enable ML-KEM-768 key encapsulation |
| `MARVEL_AUTH__PQC_SIGNING_PRIVATE_KEY` | (empty) | PEM-encoded private signing key |
| `MARVEL_AUTH__PQC_SIGNING_PUBLIC_KEY` | (empty) | PEM-encoded public verifying key |
| `MARVEL_AUTH__PQC_KEM_PRIVATE_KEY` | (empty) | PEM-encoded ML-KEM-768 decapsulation key |
| `MARVEL_AUTH__PQC_KEM_PUBLIC_KEY` | (empty) | PEM-encoded ML-KEM-768 encapsulation key |

### Key Generation at Startup

If no PQC signing keys are configured, the server generates new keys at startup:
- **ML-DSA-44**: Uses `SigningKey::generate()` (deterministic, uses system RNG via `getrandom`)
- **SLH-DSA-SHAKE-128f**: Uses `SigningKey::new(&mut rng)` (randomized)
- **ML-KEM-768**: Uses `MlKem768::generate_keypair()` (if `pqc_use_kem` is enabled)

## Seeded Admin User

### Default Admin

| Field | Value |
|-------|-------|
| Email | `admin@marvel-app.example.com` |
| Role | `admin` |
| Password Hash | Placeholder Argon2id hash (no known password) |

The seeded admin password hash in `20240101000009_seed_data.rs` is a placeholder with no known password. It exists only to seed the admin user record; you can't log in as this user until you set a real hash in the database.

### Security Note

The default admin user should have its password updated immediately after first login, or the user should be deleted and a new admin created via the registration flow.

## Security Considerations

1. **Token storage**: The frontend stores tokens in local storage. For production, consider using HTTP-only cookies for better security.
2. **Token revocation**: Logout stores SHA-256 hashes of the access token (and the refresh token, if sent) in `revoked_tokens` with their expiry. Verification and refresh reject revoked tokens. Expired rows are not purged automatically yet.
3. **Role enforcement**: Roles are not currently enforced at the handler level.
4. **Password requirements**: Minimum 8 characters, maximum 128 characters. Must contain uppercase, lowercase, and digit.
5. **Rate limiting**: Applied to all endpoints to prevent brute-force attacks.
6. **HTTPS**: In production, terminate TLS at a reverse proxy. The `[acme]` settings exist but the API doesn't implement ACME.
7. **PQC key management**: Private signing keys should be provided via environment variables or config files in production. Auto-generated keys are ephemeral: every restart invalidates all tokens, and separate API instances can't verify each other's tokens.
