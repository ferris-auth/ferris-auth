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

Run `cargo run --locked -p better-auth-sea-orm-adapter --example dialects`
at the workspace root for synthetic statements in SQLite, PostgreSQL and
MySQL dialects. The full authentication runtime currently uses libSQL.
See the guide for provider requirements and remaining SQL.
