# MCP

**Unsupported.** The MCP factory decorates the OAuth provider declaration and shares its plugin ID. Do not register both. The builder rejects each declaration. Neither an authorization server nor a protected MCP endpoint starts.

The native reference exercises a separate OAuth provider with authorization-code delegation. That client configuration gives no authority to a daemon or an agent. Rust has no corresponding token exchange, resource discovery or MCP middleware here.

The provider declaration also fails independently.

```rust
use better_auth::{Builder, plugins::oauth_provider};
assert!(Builder::default().plugin(oauth_provider()).is_err());
```

See the [native OAuth provider](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/plugins/oauth-provider/index.mdx).

```rust
use better_auth::{Builder, plugins::{mcp}};
assert!(Builder::default().plugin(mcp()).is_err());
```

[Native Better Auth 1.7.31 reference](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/plugins/mcp.mdx)
