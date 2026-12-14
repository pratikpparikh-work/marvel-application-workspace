# Authentication Guide

This guide covers account registration, login, logout, and token management.

## Account Registration

### Requirements

| Field | Requirement |
|-------|-------------|
| Email | Must be a valid email address (must contain `@`) |
| Password | 8-128 characters, must include at least one uppercase letter, one lowercase letter, and one digit |
| Confirm Password | Must match the password |

### Steps

1. Navigate to the **Register** page (click "Register" in the header navigation)
2. Enter your email address
3. Enter a password (minimum 8 characters, must include uppercase, lowercase, and digit)
4. Confirm your password
5. Click **Register**

Upon successful registration:
- Your account is created
- You are redirected to the **Login** page
- A success toast notification appears

### Default Role

New users are assigned the **user** role by default.

## Logging In

### Steps

1. Navigate to the **Login** page (click "Login" in the header navigation)
2. Enter your email address
3. Enter your password
4. Click **Login**

Upon successful login:
- Your access token and refresh token are received from the server
- The access token is stored for API requests
- Your user information (ID, email, role) is stored in the auth store
- You are redirected to the **Characters** page
- A success toast notification appears

### Session Persistence

- The access token is stored in the frontend's auth store
- On page refresh, the token persists in local storage
- If the token expires, you will need to log in again or use the refresh token

## Logging Out

1. Click **Logout** in the header navigation
2. The app asks the API to revoke your token, so it can't be reused
3. Your session is cleared and you are redirected to the **Login** page

If the API restarts without persistent signing keys, every session ends and you'll be asked to log in again.

## Token Management

### Access Tokens

- **Expiry**: 1 hour (3,600 seconds)
- **Algorithm**: ML-DSA-44 (default) or SLH-DSA-SHAKE-128f (post-quantum)
- **Format**: `header.payload.signature` (base64url-encoded)
- **Claims**: User ID (`sub`), email, role, token type, expiration (`exp`), issued-at (`iat`)

### Refresh Tokens

- **Expiry**: 7 days (604,800 seconds)
- Used to obtain a new access token without re-authenticating

### Token Refresh

The frontend does not automatically refresh tokens. If your access token expires:
1. You will see an authentication error on the next API request
2. You will need to log in again with your credentials

If the refresh token also expires, you will need to log in again.

## Security Notes

- Passwords are hashed using **Argon2id** with:
  - Memory cost: 65,536 KB (64 MB)
  - Time cost: 3 iterations
  - Parallelism: 4 threads
- The default admin user is seeded with email `admin@marvel-app.example.com`
- The seeded admin password is a placeholder hash and should be changed after first login
- PQC signing keys are auto-generated at startup if not configured via environment variables

## Troubleshooting

### "Login failed" Error

- Ensure your email and password are correct
- Check that the API server is running
- Verify the API URL is correct (`MARVEL_API_URL` environment variable)

### "Registration failed" Error

- Ensure your email is valid (contains `@`)
- Ensure your password is 8-128 characters with at least one uppercase letter, one lowercase letter, and one digit
- Check that the email is not already registered

See the [Troubleshooting Guide](../troubleshooting.md) for more help.
