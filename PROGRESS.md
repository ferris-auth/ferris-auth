# Checkpoint 1

Implemented username/password, session and sign-out, password changes, encrypted TOTP and recovery, user-verified WebAuthn, Teams and scoped API keys. Offline verification includes software authenticators, replay denial, revocation, untrusted origin and challenge rejection. The initial differential run exposed organization key deletion and response shape differences. Retesting after changes.

Strict policy requires an active membership, denies virtual login, invalidates bans and removed memberships, stores only token digests, returns no raw session token in JSON and uses a secure host-only cookie. This differs from upstream defaults. No impersonation or public signup. Passkey serialization, factor workflow and key metadata differ.

Next steps include plugin registration and optional schema, differential coverage, administrative routes and explicit handling of unsupported plugins. No production readiness claim.
