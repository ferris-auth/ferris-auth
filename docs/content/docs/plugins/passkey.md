# Passkey

**Custom WebAuthn ceremonies.** The passkey crate constructs the relying party from the configured origin. The main crate owns the handlers. Use the interactive profile with username, admin and organization.

Under `/api/auth/passkey`, POST to `/register` with a password or `/login` with username and optional Turnstile response. POST `/finish` with the ceremony handle, credential and optional factor code. GET the base path to list enrolled credentials. POST `/revoke` to remove one.

The implementation requires user verification. A software authenticator exercised round trip, replay denial and revocation. The upstream GET `/api/auth/passkey/generate-register-options` returned 404. No browser or hardware compatibility claim follows from these tests.

```rust
use ferris_auth::{Builder, plugins::{passkey}};
let builder = Builder::default().plugin(passkey()).unwrap();
assert!(builder.plugins().has("passkey"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/passkey.mdx)
