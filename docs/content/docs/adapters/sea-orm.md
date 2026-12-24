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

## Use the same adapter throughout

Pass the same choice to `bootstrap_with` for standalone installation and
to `Organization::call_with` or `provision_with` for server-side operations.
The unqualified helpers retain the original direct libSQL behavior.
The API key crate accepts `adapter.key_compiler()` through `call_with` and
`verify_key_with`. Phone's isolated service has `with_adapter` and remains
unavailable as an HTTP plugin.

Selected plans cover installation markers, bootstrap, credential and
session operations, MFA, WebAuthn, admin reads, organization membership,
Teams, keys and phone state. The adapter binds statement values on the
existing connection. Writes, rollback and commit remain under the owning
application transaction. Schema introspection, DDL, triggers and
transaction control stay native. A host may pass additional typed
SeaQuery builders to `SeaOrmAdapter::read` and `write` for its own policy
tables. Host routes and schemas remain the host's responsibility.

## Provider boundary

The Axum builder uses libSQL. For PostgreSQL an application may supply
its own SeaORM connection or transaction to the [executor](../../../../packages/sea-orm-adapter/src/executor.rs).
Enable the PostgreSQL driver on the application's SeaORM dependency.
Use an equivalent schema with quoted identifiers, text UUIDs, BIGINT
milliseconds, BOOLEAN flags, BYTEA secrets and matching membership and
session views. Use `unique` for bounded identity reads. Reject missing
or ambiguous results and unexpected affected counts. Discard the whole
transaction on failure. Do not log statements, values or private rows.

PostgreSQL statement execution does not include a PostgreSQL router or
schema installer in this patch. MySQL and MariaDB are deferred. The
libSQL build requires no SQLx driver.

## Reproduce

```sh
python3 -B test/layout.py
cargo test --locked --workspace --all-targets
cargo test --locked --workspace --all-targets --features sea-orm
```

See the [switch test](../../../../packages/better-auth/tests/adapter.rs),
[binary round trip](../../../../packages/better-auth/tests/binary.rs)
and [adapter package](../../../../packages/sea-orm-adapter/README.md).
