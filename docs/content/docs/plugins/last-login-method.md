# Last Login Method

**Cookie hint.** Add this hook to the interactive profile. The hook observes a successful response carrying a fresh session cookie. It writes `__Host-better-auth.last_used_login_method` with value `username` after username login or `passkey` after successful passkey sign-in.

The hint uses Path /, Secure, SameSite=Lax and a 30-day lifetime. It is readable by the UI. Never use its value to authorize a request. Failed login and clearing a session do not set a new hint. The registration test checks the username path with and without the hook. The default profile needs no user column.

The public `resolve_method` helper recognizes username and phone-number sign-in paths. Resolving a name does not activate phone routes or set cookies.

```rust
use ferris_auth::{Builder, plugins::{last_login_method}};
let builder = Builder::default().plugin(last_login_method()).unwrap();
assert!(builder.plugins().has("last-login-method"));
```

## Cookie approval

Set `before_store_cookie_async` to check whether the readable hint should
be written after successful sign-in. The synchronous veto runs first.
The async check sees the route and resolved method. A denial or one-second
timeout skips the hint. The session and optional database method keep
their own lifecycle.

## Optional database storage

Set `LastLoginOptions::store_in_database` to `true` on a fresh standalone
interactive profile. The installer adds the nullable upstream
`user.lastLoginMethod` column. Existing schema markers prevent silently
switching modes on an initialized database. Managed routes reject the
option.

The hook records the resolved method after the session commits and
checks that the session is still eligible. It leaves cookie settings
independent. Failed login and logout leave the stored method alone.
Ferris has no public sign-up hook and does not expose the stored method
in session responses.

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/last-login-method.mdx)
