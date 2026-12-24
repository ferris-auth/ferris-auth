# Username

**Interactive login.** Register username, admin and organization together before calling `Builder::build`. This example verifies registration only. The team switch may be off.

POST `/api/auth/sign-in/username` with JSON fields `username` and `password`. Include `code` for an enrolled factor and `turnstile` when configured. Use the configured Origin. A bad password and an unknown user both return 401 with `INVALID_USERNAME_OR_PASSWORD`. Missing password returns 400.

Successful login selects a current organization and issues a secure host-only session cookie for eight hours. The JSON omits the raw token. Read with GET `/api/auth/get-session` and close with POST `/api/auth/sign-out`. Invalidated sessions return null and clear stale cookies. Signup is disabled by default. Virtual users cannot log in.

```rust
use ferris_auth::{Builder, plugins::{username}};
let builder = Builder::default().plugin(username()).unwrap();
assert!(builder.plugins().has("username"));
```

## Standalone account signup

To enable account registration on a standalone router, register
`plugins::username_with_signup()` instead of `plugins::username()`.
POST `/api/auth/sign-up/email` with `name`, `email`, `password` and optional
`username` and `displayUsername`. Provide `turnstile` when configured.
Use `UsernameWriteOptions` and `UsernameDisplayOptions` as server-side
Axum extensions for configured normalization. Ferris applies its 15–128
character password policy.

A successful signup returns `{token:null,user}` without setting a cookie.
It creates an unverified ordinary user and a hashed credential atomically.
The signup route never creates a membership or selects an organization.
Sign-in requires an eligible membership, owned by the deployment's
separate enrollment policy. Email verification delivery, automatic
sign-in, and managed-host signup are outside this profile.

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/username.mdx)
