# Checkpoint 1

Optional [SeaORM adapter](docs/content/docs/adapters/sea-orm.md) on main. Active transport remains libSQL.

Implemented username/password, session and sign-out, password changes, encrypted TOTP and recovery, user-verified WebAuthn, Teams and scoped API keys. Offline verification includes software authenticators, replay denial, revocation, untrusted origin and challenge rejection. The initial differential run exposed organization key deletion and response shape differences. Retesting after changes.

Strict policy requires an active membership, denies virtual login, invalidates bans and removed memberships, stores only token digests, returns no raw session token in JSON and uses a secure host-only cookie. This differs from upstream defaults. No impersonation or public signup. Passkey serialization, factor workflow and key metadata differ.

Next steps include plugin registration and optional schema, differential coverage, administrative routes and explicit handling of unsupported plugins. No production readiness claim.

The second run against 1.7.31 completed 42 steps. 14 exact, 23 different payloads or cookie flags, three fixture operations, two stricter policy outcomes. Both organization and user key deletion and subsequent empty lists now pass. Upstream still returns a session after direct ban or member deletion, the strict Rust profile denies both. Additional plugin crates represent declarations until mounted and tested.
Eight Rust tests passed after the crate split. Unsupported phone, JWT and OAuth/MCP registrations return explicit errors.

Checkpoint 3. Fourteen Rust tests passed. Pinned 42-step comparison returned 20 exact, 15 explicit profile differences, 3 fixture operations and 4 differences in redacted key metadata (start and prefix). No functional scenario failed. The strict differential command still exits nonzero until exact parity. Team and organization timestamps, deletion and clearing revoked cookies now match.
Layout checkpoint. Six upstream package directories, no extensions crate. Fourteen workspace tests and the layout regression check passed. No wire behavior change intended. Registration integration remains in progress.

Main branch checkpoint. All six private crates inherit 1.7.31 to identify the reference target. No release or parity implied. Workspace tests 14 passed, metadata negative checks passed in both Rust and JavaScript. The pinned 42-step rerun gave 24 exact, 15 profile differences and 3 controls. The adapter now validates start and null prefix before masking. Native registration probe detected missing JWT dependency when MCP is enabled without JWT. No hosted checks.
Phone module. Ten synthetic phone tests passed, including verification rollback, invalid input and rate limits. Phone transport and session issuance are unconnected. Registration fails explicitly. Last-login hook implementation awaits registration. JWT remains unsupported.

Builder checkpoint. 27 offline workspace all-target tests passed. Ordered registration rejects duplicates. Tests verify empty registry, Teams on/off, key config isolation, disabled factor and passkey tables/routes, failure and success login cookies, and refusal to reopen under an incompatible schema. Interactive mode currently requires explicit username + admin + organization together. No phone, JWT, OAuth or MCP activation. Core alone cannot issue interactive sessions. Full parity and independent activation of every plugin remain open.

v1.7.31 candidate. Admin reads passed seven tests including disabled plugin, expired sessions, member loss, virtual exclusion and permission denial. All-target total 34 passed. Latest 42-step comparison gave 24 exact, 15 profile differences, 3 fixture operations. See [scope and limitations](docs/v1.7.31.md). Runtime measured 115 upstream fields plus 13 local fields. The two upstream factor and passkey paths remain absent. Phone, JWT, OAuth, MCP and Agent Auth are not active.
