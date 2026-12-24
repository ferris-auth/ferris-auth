# Passkey

**Custom WebAuthn ceremonies.** The [passkey crate](../../../../packages/passkey/src) owns WebAuthn and credential routes. The main crate supplies the application session, captcha, additional factor and storage integrations. Use the interactive profile with username, admin and organization.

Under `/api/auth/passkey`, POST to `/register` with a password or `/login` with username and optional Turnstile response. POST `/finish` with the ceremony handle, credential and optional factor code. GET the base path to list enrolled credentials. POST `/revoke` to remove one.

The implementation requires user verification. A software authenticator exercised round trip, replay denial and revocation. The Rust router does not serve upstream’s GET `/api/auth/passkey/generate-register-options`. Registration and login keep the custom request and response formats. No browser or hardware compatibility claim follows from these tests.

```rust
use ferris_auth::{Builder, plugins::{passkey}};
let builder = Builder::default().plugin(passkey()).unwrap();
assert!(builder.plugins().has("passkey"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/passkey.mdx)

## Host boundary

Standalone profiles also expose GET `/list-user-passkeys` and POST
`/update-passkey` and `/delete-passkey` under the same prefix. Managed
hosts keep the original password-confirmed enrollment and removal routes.
Credential listings omit the serialized WebAuthn public key record.

The [Host and Storage traits](../../../../packages/passkey/src/host.rs)
keep the plugin independent of a specific database. The
[facade integration](../../../../packages/ferris-auth/src/auth/identity/passkeys.rs)
uses the configured adapter. The host checks the current session and
revalidates the user and any second factor before issuing a login.
Storage must atomically consume the short-lived challenge, enforce
the registration owner and update counters conditionally.

Run `cargo test --locked -p ferris-auth-passkey --test plugin` from the
workspace to exercise a software authenticator against a synthetic host.
For the real facade, run `cargo test --locked -p ferris-auth --lib passkey`
and repeat with `--features sea-orm` before the test filter.
