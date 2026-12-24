# Native schema checks

[Native SQLite installation](native-sqlite.md) uses the physical schema
from migrations. The default builder and PostgreSQL retain their existing
profiles. Their separate logical checks and exceptions are described below.

[The generator](../../../../packages/better-auth/tests/schema/upstream.mjs)
runs Better Auth 1.7.32 getAuthTables and native migrations in disposable
SQLite databases. It adds one plugin at a time. Teams is an option of
organization. Last-login hints are cookie-only and must add zero fields.
Turnstile checks requests without a model. Disabled plugins contribute
nothing. To verify the checked-in fixture from the repository root, install
the pinned reference packages, then run the following commands.

```sh
(cd test/reference && npm ci --ignore-scripts --no-audit --no-fund)
cd packages/better-auth/tests/schema
node upstream.mjs ../../../../test/reference/node_modules
```

Use `--write` only to review an upstream change. It also replaces the native DDL.
The [catalog tests](../../../../packages/better-auth/tests/schema.rs) open
real installed databases for nine profiles. They reject missing and extra
table fields. Run the normal workspace tests and the
[disposable PostgreSQL suite](postgres.md). The full profile covers 115
upstream fields across 12 tables. The gate checks physical types,
nullability, defaults, primary and single-field unique keys, single-field
foreign keys and their delete behavior. Separate tests exercise composite
relationships, trigger effects, revocation, membership keys and quotas.

## Explicit storage rules

IDs are checked UUIDv7 text. Dates are signed millisecond integers populated
by the service, including native creation-time defaults. SQLite flags use
integer values and PostgreSQL flags use booleans. The [exception list](../../../../packages/better-auth/tests/schema/policy.txt)
matches the exact original definition before substituting any rule.

- Roles default to user. Login requires a current organization. Privilege,
  ban, enrollment and quota flags or counters cannot be ambiguous nulls.
- Encrypted factor seeds are bytes. A single factor belongs to each enrolled
  user. Verification starts false until the enrollment proof succeeds.
- Team and passkey writes record timestamps. Credential IDs and stored key
  digests must be unique. The issuer writes the API rate window and maximum
  explicitly. Application-specific limits stay with the issuer.
- The invitation inviter reference restricts deletion until invitations are
  resolved. The native SQLite generator cascades. Neither provider changes
  existing deletion behavior during this update.
- The installer tracks auth_schema and, for interactive profiles, auth_install.
  factor_session and factor_state track MFA proofs, attempts and replay.
  key_scope binds the issuer and organization. These are separate from plugin
  fields. auth_user, human_member and eligible_session are policy views.

The standalone libSQL Teams-only profile adds missing count triggers on
open without changing the profile fingerprint. Subsequent roster mutations
recompute the count. Existing counts are not rewritten on open. No host
schema, credential or cookie migration is included.
