# Source map

The [1.7.31 tree](https://github.com/better-auth/better-auth/tree/4428f08025f4183537a6c29fc924d994a9f974a1/packages) defines the package and plugin directory names. Rust entry points use lib.rs and mod.rs.

* [Main library](../packages/better-auth/src) has [auth](../packages/better-auth/src/auth), [API routes](../packages/better-auth/src/api/routes), [cookies](../packages/better-auth/src/cookies), [crypto](../packages/better-auth/src/crypto), [database](../packages/better-auth/src/db) and [built-ins](../packages/better-auth/src/plugins).
* [Core](../packages/core/src) owns registry types.
* [SeaORM adapter](../packages/sea-orm-adapter) compiles identity queries for the [optional adapter](../packages/better-auth/src/adapters/sea-orm-adapter).
* [API key routes](../packages/api-key/src/routes) include issuance, lookup and verification.
* [Passkey](../packages/passkey/src) currently constructs the relying party. HTTP ceremonies remain in the main crate.
* [MCP](../packages/mcp/src) decorates the [OAuth provider](../packages/oauth-provider/src) declaration. Neither provider is implemented.
* [Reference](../test/reference) and [comparisons](../test/compare) run independently of live applications.

Run python3 test/layout.py to check package placement and source limits.
