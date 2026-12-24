# Authorization-code profile

The optional [OAuth and MCP profile](docs/content/docs/plugins/mcp.md) has
working code issuance, S256 exchange, EdDSA verification and live grant
checks on both libSQL and PostgreSQL. The top-level provider tests use
disposable fixtures. Reproduce with the following commands.

```sh
node test/reference/protocol.mjs
cargo test --locked -p better-auth --features sea-orm --test provider
cargo test --locked -p better-auth --features postgres --test provider postgres::postgres_flow -- --ignored --exact
```

The JavaScript comparison needs the pinned test/reference dependencies.
The last command requires TEST_PG, a private Unix socket directory with
a disposable empty mcp_fixture database and local postgres role.
The mcp_wire example emits synthetic material to a pipe only. Use a trusted
offline verifier and never redirect token output to a file or logs.
The reference checks cover the declared profile, not all upstream options.

# PostgreSQL candidate

The optional [PostgreSQL router](docs/content/docs/adapters/postgres.md)
uses the same handlers and typed operations on an isolated pool. The
PostgreSQL 18.7 disposable tests passed bootstrap, authentication, admin
reads, Teams, key issue and revocation, password change, membership loss,
logout, software WebAuthn, TOTP and recovery replay. Nine profiles passed
[native catalog checks](docs/content/docs/adapters/schema.md) on both
providers. Separate libSQL host-managed routes remain available. No
automatic provider migration. MySQL and MariaDB are deferred.

# SeaORM follow-up

The expanded [adapter](docs/content/docs/adapters/sea-orm.md) covers runtime operations for the supported identity and plugin flows. It preserves the direct libSQL default. Tests exercise both paths, including bootstrap, quota rejection, rollback, binary parameters, TOTP, WebAuthn, Teams and the isolated phone service. The feature run passed 56 tests and the default run passed 54.

The previous patch provided a native statement executor without the PostgreSQL router.

# 1.7.32 reference update

[Scope, evidence and limitations](docs/v1.7.32.md). The default and SeaORM feature runs each passed 43 tests. The native reference checked quota rejection, TOTP issuer, username and phone hints and empty deletion. Six comparison harness tests and 34 release tests passed. The 42-step comparison remains intentionally nonzero. The Rust profile denies sessions after membership loss or a ban and clears stale cookies.

## Earlier checkpoints

[History through v1.7.31](docs/progress-1.7.31.md)
