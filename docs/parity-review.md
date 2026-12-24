# Tracking the Better Auth 1.7.32 server port

Use synthetic requests against an isolated store. Compare status, error codes,
body shape, cookies, database effects and the next request after revocation.
Run the same cases with direct libSQL and SeaORM. Exercise PostgreSQL with the
disposable test in `tests/postgres.rs` in the facade crate. A passing focused
test does not imply complete plugin parity.

## Covered on the review branch

* Username availability and sign-in validation, callback location and transient
  cookie. Existing accounts with historical username formats can still log in.
* Superadmin session listing and revocation, ban and unban, explicit human
  role changes. Session IDs can be used for revocation. Never export token
  digests or bearer tokens in account listings.
* Administrator human provisioning with optional credentials, normalized
  email and username, case-preserving display name, user or admin role only.
  No automatic membership, sign-in or privilege assignment.
* Administrator updates for name and HTTPS image. Credential insert or
  replacement for another human below superadmin revokes all their sessions
  atomically. Current actor permission checks ignore client identity claims.
* [Organization lifecycle, limits and member provisioning](organization-review.md).
  Current member and role, tenant selection by ID or slug, details,
  verified-email invitation lifecycle, scalar member filters, sorting, pagination,
  teams, roster and removal by ID or email. Leave and single-role changes
  require a remaining eligible owner and clear affected sessions.

* TOTP enrollment, server-only code generation, password-checked URI retrieval
  and recovery rotation. Signed-in TOTP and single-use backup verification
  return the user and never a raw bearer. Storage keeps sealed secrets and
  five hashed recovery codes. Rotation preserves attempt accounting.
* Passkey metadata listing, rename and deletion. API key listing, scoped
  reads, rename, terminal disable and server-only expired key cleanup.
* Last login cookie name, lifetime and synchronous method resolution.

These additions are standalone routes. Host-managed routing remains separate.
The strict profile requires an active membership, a human account, session
eligibility and proof of any required second factor. Self-demotion and
virtual-to-human changes are refused. Limit callbacks to the trusted origin.

[Standalone administrator review](content/docs/plugins/admin.md) covers
detached account removal and read-only, same-organization impersonation.

## Remaining conformance work

1. Username write hooks, custom normalization and email verification policy.
2. Administrator provisioning options, email and username updates, deletion,
   permission hooks, role options, impersonation and restoration semantics.
3. Invitation callbacks and multi-team invites,
   multi-role updates, role limits and custom access policies.
   The current profile caps the default members page at 100 and pages in
   memory. [Active teams](team-selection.md) require a fresh standalone profile.
4. Two-factor challenge and trusted device lifecycle, secure disable,
   configurable recovery policy and optional OTP transport. Keep replay protection.
5. Upstream passkey ceremony contracts, including
   discoverable credentials with verified origins and user verification.
6. Key configuration, metadata, expiry, permissions, quota and refill behavior.
7. Last login field readback and configurable database field name.
8. JWT lifecycle, algorithm and claim options. OAuth provider and MCP need
   client and resource management, discovery, introspection, additional
   grant types and consent lifecycle checks. Keep resource authorization
   live after token validation and test disconnect before expiry.

Run `python3 -B test/layout.py` before review. Keep signer verification,
negative controls, database constraints and managed route isolation in scope.
