# Two-factor authentication

**Custom TOTP and recovery flow.** Register alongside username, admin and organization. Supply `Config::factor_keyring` exactly when enabling this plugin. A mismatch causes build failure.

An eligible user posts their password to `/api/auth/two-factor/setup` and then a code to `/api/auth/two-factor/confirm` using the same session. The flow encrypts TOTP material, stores recovery digests and tracks pending enrollment and factor proof separately. Supply the code during subsequent username login. Protect setup responses and recovery material from logs.

The upstream `/api/auth/two-factor/enable` returned 404 in the Rust probe. Upstream clients need a separate integration. Offline tests cover enrollment, replay, recovery and ban handling.

To label new enrollments, use `two_factor_with_issuer("Example")` instead of `two_factor()`. Setup then returns a sensitive `totpURI` alongside the seed. There is no endpoint to retrieve an enrolled secret.

```rust
use ferris_auth::{Builder, plugins::{two_factor}};
let builder = Builder::default().plugin(two_factor()).unwrap();
assert!(builder.plugins().has("two-factor"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/2fa.mdx)
