# Passkey

The [passkey crate](../../../../packages/passkey/src) handles WebAuthn ceremonies and credential management. The host supplies sessions, captcha, additional factors and storage. Use the interactive profile with username, admin and organization.

```rust
use ferris_auth::{Builder, plugins::{passkey}};
let builder = Builder::default().plugin(passkey()).unwrap();
assert!(builder.plugins().has("passkey"));
```

## Standalone profile

All paths below use the `/api/auth/passkey` prefix.

| Method and path | Behavior |
| --- | --- |
| GET `/generate-register-options` | Start enrollment with a fresh session. |
| POST `/verify-registration` | Verify the credential and store it for that session's owner. |
| GET `/generate-authenticate-options` | Start discoverable login or list the current owner's allowed credentials. |
| POST `/verify-authentication` | Verify the assertion and required factors before issuing the session cookie. |
| GET `/list-user-passkeys` | List the signed-in user's credential metadata. |
| POST `/update-passkey` | Rename an owned credential using its `id` and a nonblank `name`. |
| POST `/delete-passkey` | Remove an owned credential by `id`. |

List and rename return `publicKey` as base64-encoded public COSE parameters when the stored credential can be decoded and its credential ID matches. Older records can still be renamed or deleted if this field is unavailable. The serialized WebAuthn record stays private.

## Managed profile

Managed hosts such as ODB expose only the original five routes below. These routes also remain available to standalone hosts.

POST `/register` with a password or `/login` with a username and optional Turnstile response. POST `/finish` with the ceremony handle, credential and optional factor code. GET the base path for IDs and creation times. POST `/revoke` with the ID and password to remove a credential.

## Policy and interoperability

Ferris requires user verification, uses UUID user handles and consumes a challenge once within 120 seconds. The host checks eligibility and any required factor before login. Registration is limited to ten credentials per owner. Ferris limits trimmed names to 256 UTF-8 bytes and returns the same 404 for missing and foreign IDs. These policies differ from [Better Auth 1.7.32](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/passkey.mdx).

The [host and storage traits](../../../../packages/passkey/src/host.rs) keep the plugin independent of a specific database. The [facade](../../../../packages/ferris-auth/src/auth/identity/passkeys.rs) uses the configured adapter. Storage must atomically consume the challenge, enforce the registration owner and update counters conditionally.

Use `cargo test --locked -p ferris-auth-passkey --test plugin` for a software authenticator against a synthetic host. Run `cargo test --locked -p ferris-auth --lib passkey` for the facade and repeat with `--features sea-orm` before the filter. With Node and the pinned dependencies installed in `test/reference`, append `-- --include-ignored` to run the upstream metadata and ceremony comparisons.
