# SeaORM adapter

This optional adapter is available on main after the 1.7.31 preview.
It uses [SeaORM](https://docs.rs/sea-orm/2.0.4/sea_orm/query/trait.QueryTrait.html)
to build bound statements. The Axum router still takes a shared libSQL database.

## Select it in an application

Enable the `sea-orm` Cargo feature on `better-auth`. Then choose the adapter
on the builder before calling `build` or `managed_routes`.

```rust
use better_auth::{Builder, adapters::SeaOrmAdapter};
let builder = Builder::default().adapter(SeaOrmAdapter);
assert_eq!(builder.adapter_name(), "sea-orm");
```

Continue with [plugin registration](../concepts/database.md). A builder
without this call uses direct libSQL even in a binary containing SeaORM.
Each application owns its database, origin and keys. No data conversion is
required when switching adapters against an unchanged profile. A failed
query returns an error without trying another adapter.

## Run the checks

From the repository root run the [switch test](../../../../packages/better-auth/tests/adapter.rs)
and [dialect example](../../../../packages/sea-orm-adapter/examples/dialects.rs).

```sh
cargo test --locked -p better-auth --no-default-features
cargo test --locked -p better-auth --features sea-orm --test adapter
cargo test --locked --workspace --all-targets --features sea-orm
cargo run --locked -p better-auth-sea-orm-adapter --example dialects
```

The example prints synthetic JSON lines with SQL, ordered parameters and
types. Never print parameters from live requests.

## Coverage

The adapter handles username login, user lookup after passkey verification,
credential recheck, guarded password change, membership selection, session
cleanup, guarded creation, lookup, revocation and logout. The same handlers
own authentication rules, cookie policy, hashing and transaction boundaries.
A managed host can use `Adapter::managed_session` with the single raw cookie
inside an existing transaction for protected resources.

Database installation, bootstrap, membership views and triggers, factor
proofs, WebAuthn state, organization management, admin listing and API keys
still use explicit SQL. Keep the database constraints and verified schema.

## Providers

The active transport is libSQL with bound SQLite statements. The same
operations produce SeaORM statements for PostgreSQL and MySQL. The example
targets text IDs, boolean flags, case-preserving column names and signed
64-bit millisecond timestamps. It requires equivalent human_member and
eligible_session views, including membership, ban and MFA checks. Other
providers still need native connections, compatible schema and transaction
handling before hosting the whole authentication service. SQLx drivers are
absent from the libSQL deployment.

[Documentation](../../../README.md) · [Adapter package](../../../../packages/sea-orm-adapter/README.md)
