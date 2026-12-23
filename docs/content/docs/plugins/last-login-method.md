# Last Login Method

**Cookie hint.** Add this hook to the interactive profile. The hook observes a successful response carrying a fresh session cookie. It writes `__Host-better-auth.last_used_login_method` with value `username` after username login or `passkey` after successful passkey sign-in.

The hint uses Path /, Secure, SameSite=Lax and a 30-day lifetime. It is readable by the UI. Never use its value to authorize a request. Failed login and clearing a session do not set a new hint. The registration test checks the username path with and without the hook. No dedicated endpoint or user column is required.

The public `resolve_method` helper recognizes username and phone-number sign-in paths. Resolving a name does not activate phone routes or set cookies.

```rust
use better_auth::{Builder, plugins::{last_login_method}};
let builder = Builder::default().plugin(last_login_method()).unwrap();
assert!(builder.plugins().has("last-login-method"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/last-login-method.mdx)
