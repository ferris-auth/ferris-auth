# Source map

The [1.7.32 tree](https://github.com/better-auth/better-auth/tree/5ee18a9c2e01f481a444436ad7d6eee6181df87a/packages) defines the package and plugin directory names. Rust entry points use lib.rs and mod.rs.

* [Main library](../packages/ferris-auth/src) has [auth](../packages/ferris-auth/src/auth), [API routes](../packages/ferris-auth/src/api/routes), [cookies](../packages/ferris-auth/src/cookies), [crypto](../packages/ferris-auth/src/crypto), [database](../packages/ferris-auth/src/db) and [built-ins](../packages/ferris-auth/src/plugins).
* [Core](../packages/core/src) owns registry types.
* [SeaORM adapter](../packages/sea-orm-adapter) compiles identity queries for the [optional adapter](../packages/ferris-auth/src/adapters/sea-orm-adapter).
* [API key routes](../packages/api-key/src/routes) include issuance, lookup and verification.
* [Passkey](../packages/passkey/src) owns WebAuthn, challenges and credential routes. Its [host interface](../packages/passkey/src/host.rs) connects to the application session issuer and storage.
* [MCP](../packages/mcp/src) decorates the [OAuth provider](../packages/oauth-provider/src) declaration. The [provider runtime](../packages/oauth-provider/src/provider) implements the protocol. The [facade](../packages/ferris-auth/src/provider) supplies host integration.
* [Reference](../test/reference) and [comparisons](../test/compare) run independently of live applications.

Run python3 test/layout.py to check package placement and source limits.
