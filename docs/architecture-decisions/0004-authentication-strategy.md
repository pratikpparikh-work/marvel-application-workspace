# ADR-0004: PQC + Argon2 for Authentication

## Status

Accepted

## Context

The application needs secure user authentication with:
- Password storage that is resistant to brute-force attacks
- Token-based authentication for stateless API access
- Token expiration and refresh capabilities
- Role-based access control
- Future-proof cryptography resistant to quantum computing attacks

## Decision

We will use **PQC (Post-Quantum Cryptography) tokens** for authentication and **Argon2id** for password hashing.

### Password Hashing

- **Algorithm**: Argon2id (hybrid mode)
- **Library**: `argon2` crate
- **Parameters**:
  - Memory cost: 65,536 KB (64 MB)
  - Time cost: 3 iterations
  - Parallelism: 4 threads
- **Salt**: 16-byte random salt per password

### PQC Token Configuration

- **Signing Algorithm**: ML-DSA-44 (default) or SLH-DSA-SHAKE-128f
- **Libraries**: `ml-dsa`, `slh-dsa` crates
- **Optional KEM**: ML-KEM-768 via `ml-kem` crate (for key encapsulation)
- **Access token expiry**: 1 hour (3,600 seconds)
- **Refresh token expiry**: 7 days (604,800 seconds)
- **Token format**: `header.payload.signature` (base64url-encoded JSON header and claims, PQC-signed)

### Token Claims

```json
{
  "sub": "user-uuid",
  "email": "user@example.com",
  "role": "admin",
  "exp": 1704067200,
  "iat": 1704063600,
  "typ": "access"
}
```

### Token Types

- **Access tokens**: Short-lived (1 hour), used for API authentication
- **Refresh tokens**: Long-lived (7 days), used to obtain new access tokens

### Key Management

- Keys can be configured via PEM-encoded environment variables
- If not configured, keys are auto-generated at startup (ephemeral)
- ML-DSA signing keys are 32-byte seeds
- SLH-DSA signing keys use raw byte serialization
- ML-KEM decapsulation keys are 64-byte seeds

## Consequences

- **Pros**:
  - Post-quantum secure (resistant to quantum computing attacks)
  - Stateless authentication (no server-side session storage)
  - Industry-standard password hashing (Argon2id)
  - Configurable token expiry
  - Refresh token flow for better UX
  - Optional ML-KEM key encapsulation for additional security
  - Easy to implement in frontend (Dioxus)

- **Cons**:
  - Token revocation is not implemented (tokens are valid until expiry)
  - PQC keys must be securely managed in production
  - Argon2id requires significant memory (64 MB per hash operation)
  - Larger signature sizes compared to JWT/HS256

## Security Notes

1. The default PQC algorithm is ML-DSA-44; SLH-DSA-SHAKE-128f is available as an alternative
2. If no PQC keys are configured, they are auto-generated at startup (ephemeral)
3. The seeded admin user has a placeholder password hash
4. Role-based access control is not yet enforced at the handler level
5. HTTPS/TLS is required in production (via a reverse proxy; ACME was planned but isn't implemented)

## Alternatives Considered

- **JWT/HS256**: Industry standard but vulnerable to quantum computing attacks
- **bcrypt**: Well-established but Argon2id is more resistant to GPU attacks
- **PBKDF2**: Built into many frameworks but less secure than Argon2id
- **Opaque tokens**: More secure for revocation but requires server-side storage
- **OAuth2/OIDC**: More complex, overkill for a single-application auth system
