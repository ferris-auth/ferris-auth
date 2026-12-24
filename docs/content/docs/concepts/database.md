# Architecture and database

1. [Builder](../../../../packages/better-auth/src/builder.rs) starts with an empty registry. Each plugin call can fail. Propagate errors before opening the router.
2. Interactive login needs username, admin and organization together. The organization boolean controls Teams. With two-factor enabled supply a factor keyring. Omit it otherwise.
3. Build takes a shared database handle and [Config](../../../../packages/better-auth/src/lib.rs). It checks the selected profile, constructs routes and installs the schema before returning the router. A changed schema selection on a previously initialized store can fail. There is no automatic migration.
4. The application mounts the router and enforces its own resource permissions. A session alone cannot establish access to a particular machine or account.

The tested seven-plugin setup includes 115 upstream fields. Five local tables hold the schema fingerprint, home organization, factor session and replay state, and API key scope. Matching field names do not guarantee compatible cookie formats, password hashes or session semantics.

[Contents](../../../README.md) · [Upstream database](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/concepts/database.mdx)

## Portability

Builder takes Arc<libsql::Database> and returns axum::Router. A Tower caller can send requests in process, as the quickstart does. A different HTTP framework would need an adapter for requests, responses and cookies. The [PostgreSQL installer](../adapters/postgres.md) uses a separate pool and schema. Direct libSQL is the default. The optional SeaORM adapter compiles bound statements for the same transport.

## Host-managed identity

After the 1.7.31 preview, Builder::managed_routes adds an opt-in integration
for applications that already enforce the strict schema. It probes identity
columns and membership views and returns relative identity routes without
installing tables or mounting administrative, team or key handlers. The host
must validate its own triggers, manage bootstrap, and provide the same stable
factor encryption context as its existing records. Login and get-session
use a shared session shape with integer millisecond expiry. The standalone
builder and its JSON contract remain unchanged.
