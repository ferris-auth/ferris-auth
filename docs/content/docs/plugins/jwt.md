# JWT

**Unsupported.** The Rust factory declares an ID. Registration rejects it before a router can be built. No JWT minting, key rotation, or GET `/api/auth/jwks` is supplied by this plugin. The Rust login session cookie remains a separate mechanism.

The native JavaScript reference checks that leaving MCP enabled while removing JWT fails initialization with `jwt_config`. That test describes JavaScript dependency behavior. It does not provide a Rust token issuer.

```rust
use better_auth::{Builder, plugins::{jwt}};
assert!(Builder::default().plugin(jwt()).is_err());
```

[Native Better Auth 1.7.31 reference](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/plugins/jwt.mdx)
