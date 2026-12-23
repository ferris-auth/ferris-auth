# Architecture and database

1. [Builder](../../../../packages/better-auth/src/builder.rs) starts with an empty registry. Each plugin call can fail. Propagate errors before opening the router.
2. Interactive login needs username, admin and organization together. The organization boolean controls Teams. With two-factor enabled supply a factor keyring. Omit it otherwise.
3. Build takes a shared database handle and [Config](../../../../packages/better-auth/src/lib.rs). It checks the selected profile, constructs routes and installs the schema before returning the router. A changed schema selection on a previously initialized store can fail. There is no automatic migration.
4. The application mounts the router and enforces its own resource permissions. A session alone cannot establish access to a particular machine or account.

The tested seven-plugin setup includes 115 upstream fields. Five local tables hold the schema fingerprint, home organization, factor session and replay state, and API key scope. Matching field names do not guarantee compatible cookie formats, password hashes or session semantics.

[Contents](../../../README.md) · [Upstream database](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/concepts/database.mdx)
