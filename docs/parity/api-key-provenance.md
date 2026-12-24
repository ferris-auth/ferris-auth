# Standalone API-key disable provenance

The API-key crate exports PostgreSQL and SQLite schema fragments in
`provenance`. Neither the existing installers nor public endpoints use them
yet. This keeps installed standalone fingerprints and host-managed ODB
unchanged. The table starts empty. Disabled keys with no marker are terminal.

The marker belongs to the key scope and is removed when that scope is
deleted. SQLite also removes it explicitly on either key or scope deletion
so the invariant holds with foreign keys disabled. Any write to the enabled
column clears the marker, including writing false to a row already disabled.
Name-only updates leave the marker in place.

## Installer contract

Add the fragment to a fresh standalone API-key profile only. Include the
fragment in its recognized schema marker. Preserve both current standalone
marker variants and leave their capability disabled. The recognized
provenance marker enables the capability only after the installer has
committed the new schema. Do not probe for the table and infer authority
from its mere presence. Do not run this fragment in a host-managed
installation, or add markers for existing disabled keys.

Split the PostgreSQL fragment at `-- next` and use the existing
transactional installer with its controlled search path. Both fragments
require the existing API-key and scope tables. They do not alter either.

## Runtime contract

Keep the default host API and its terminal revocation rules unchanged.
Standalone management may use the capability only after checking the
acting session, live issuer eligibility, tenant, ownership, key config and
expiry. Enforce the conditions in the write itself.

- An owner disable marks provenance only if the eligible key actually
  changed from enabled to disabled. Perform the guarded write and insert
  the marker in the same transaction. A repeated disable on an already
  disabled key must neither create provenance nor erase evidence of
  terminal revocation.
- The enable write requires disabled state and the marker. Keep the live
  ownership, scope and expiry predicates in that write. The trigger clears
  the consumed marker. Any other write changing enabled retains the
  existing terminal path.
- Split name-only edits from enabled edits. The existing combined Edit
  query includes enabled even on rename, so it must stay off the new
  standalone capability path.
- Run these transitions in the existing SQLite immediate or PostgreSQL
  serializable transactions. Apply the same behavior to direct and
  SeaORM libSQL. Preserve current error handling for revoked keys.

## Gate

Run `python3 -B test/key-provenance.py` for the isolated storage fixture.
It uses the actual standalone fixture and revocation triggers and covers
manual restore, rename, legacy disabled rows with no provenance, repeated
terminal disable, membership loss/rejoin, bans, demotion, key and scope
deletion, scope recreation and transaction rollback.

Before enabling the capability, add real adapter and HTTP fixtures for
manual-owner restore and revocation, old-marker reopen, and concurrent
management and revocation on a disposable PostgreSQL server.
