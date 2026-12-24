# SeaORM adapter for Better Auth Rust

Use the [selection guide](../../docs/content/docs/adapters/sea-orm.md) and
[application example](../better-auth/tests/adapter.rs). The optional
`sea-orm` feature in the main package makes this adapter available.
Select it with `Builder::default().adapter(SeaOrmAdapter)`. Direct libSQL
remains the default on each builder.

[SeaORM 2.0.4](https://docs.rs/sea-orm/2.0.4/sea_orm/) builds
[typed queries](src/queries.rs) and [guarded writes](src/queries/writes.rs).
The [binder](src/bind.rs) converts SQLite values into libSQL parameters.
The caller supplies the transaction. No SQLx pool or embedded engine is
required for remote use. Never log statements with their values.

The [native executor](src/executor.rs) uses a caller-supplied SeaORM
connection or transaction for PostgreSQL statements. See the application
guide for type and schema requirements. The main package adds a standalone [PostgreSQL router](../../docs/content/docs/adapters/postgres.md).
MySQL and MariaDB remain deferred.

Run `python3 -B test/layout.py` at the root and test both
`cargo test --locked --workspace --all-targets` and the same command
with `--features better-auth/sea-orm`. The [guard](../../test/routing.py) checks
runtime source boundaries. The tests cover rollback, MFA, passkeys,
membership and key verification with synthetic data.
