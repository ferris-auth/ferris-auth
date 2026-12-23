# Username

**Interactive login.** Register username, admin and organization together before calling `Builder::build`. This example verifies registration only. The team switch may be off.

POST `/api/auth/sign-in/username` with JSON fields `username` and `password`. Include `code` for an enrolled factor and `turnstile` when configured. Use the configured Origin. A bad password and an unknown user both return 401 with `INVALID_USERNAME_OR_PASSWORD`. Missing password returns 400.

Successful login selects a current organization and issues a secure host-only session cookie for eight hours. The JSON omits the raw token. Read with GET `/api/auth/get-session` and close with POST `/api/auth/sign-out`. Invalidated sessions return null and clear stale cookies. Public signup and virtual login are unavailable.

```rust
use better_auth::{Builder, plugins::{username}};
let builder = Builder::default().plugin(username()).unwrap();
assert!(builder.plugins().has("username"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/username.mdx)
