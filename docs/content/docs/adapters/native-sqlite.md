# Native SQLite installation

For a new, dedicated libSQL database, register username, admin, organization
with Teams, two-factor, passkey and API key. Last Login Method is optional
and adds no storage. Supply the factor keyring through the host configuration.
Use the same adapter at bootstrap and when serving requests.

```rust
let router = builder.build_native_sqlite(database, config).await?;
```

The [example under test](../../../../packages/better-auth/src/auth/identity/tests/native.rs)
installs, reopens and authenticates. A different profile's fingerprint
causes startup to fail. The original builder keeps its original installer.
Neither path converts existing data.

[The reference generator](../../../../packages/better-auth/tests/schema/upstream.mjs)
captures the executed SQLite CREATE statements from Better Auth 1.7.32.
[The catalog test](../../../../packages/better-auth/tests/schema.rs)
compares all 115 physical columns, positions, raw defaults, nullability,
primary keys, 11 foreign keys with actions and 34 ordered indexes with
collations, uniqueness and origin on libSQL.

## Policy and representation

The 12 tables and their indexes have the same definitions as the selected
upstream plugins. Native SQL has no defaults in this profile. The issuer
supplies required values at write time. Session dates are still integer
epoch milliseconds in DATE columns. Encrypted TOTP envelopes are hex text,
and recovery codes are digests. The previous installer uses encrypted bytes.
The declaration match does not make account or session data interchangeable
with another issuer.

Additional guards enforce UUIDv7, identity kind, case-insensitive login
uniqueness, tenant boundaries, scoped API keys, membership, proof and
revocation rules. An outstanding invitation blocks deleting its inviter
despite the native cascading FK. A trigger enforces one factor per owner.
The state table references the user and validates a corresponding factor
because the native factor owner index is nonunique. Retried setup addresses
the existing factor by primary key, checks its owner and only updates
unverified rows inside the transaction.

[Shared batches](../../../../packages/better-auth/src/db/native/mod.rs) are
for hosts taking responsibility for installation, identity policy views,
workspace ownership, startup checks and rollback. They contain no accounts.
Use the [profile checks](schema.md) before adoption. No hosted service,
migration, plugin activation or cross-application login is implied.
