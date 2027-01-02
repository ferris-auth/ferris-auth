# API guide

The [quickstart](../../../../packages/ferris-auth/examples/quickstart.rs) uses tower ServiceExt to exercise the real Axum router. Send requests from the configured origin. Use JSON for POST bodies and retain cookies in a cookie jar.

| Method and route | Input | Result in the username example |
| --- | --- | --- |
| POST /api/auth/sign-in/username | username and password | Sets the session cookie after successful checks |
| GET /api/auth/get-session | Current cookie if present | User and session, or JSON null when anonymous |
| POST /api/auth/sign-out | Empty JSON object and current cookie | Revokes the session and clears the cookie |

Treat the host-only Secure HttpOnly cookie as private. Browser code should request session state through get-session. Never parse a token from a response body or rely on a last-login hint for authorization.

A missing password and an incorrect password exercise distinct validation and authentication errors. A ban or loss of membership invalidates access even when a browser still holds a cookie. The [parity example](../basic-usage.md) turns missing routes or methods into an unsupported marker. Real clients receive HTTP responses directly.

## Manage your sessions

With the standalone username profile, GET `/list-sessions` returns active sessions for the signed-in user. Sign in again if the current session is at least 24 hours old. Send the configured Origin and session cookie on every request.

Pass the selected entry’s `token` field to POST `/revoke-session`. The field is a revocation handle derived from the session ID. It cannot sign anyone in. Ferris stores only a digest of each login token and omits the digest from responses. A trusted caller can also pass an original session token. A missing or foreign session produces the same successful response.

POST `/revoke-other-sessions` keeps the current session. POST `/revoke-sessions` signs out everywhere. Revoking the current session clears its cookie.

## Check a credential on the server

`Builder::build_with_api` and `Builder::managed_with_api` return a router and a shared `ServerApi`. Use `verify_password` with the current request headers and password. The password check runs on the server only. Use `verify_totp` for a current six-digit authenticator code on an enrolled session. The code is consumed once. Recovery codes cannot satisfy this check. Both methods return `Ok(())` on success and leave the session unchanged.

Pass headers after trusted cookie mapping. Enforce request origin, rate limits and resource permissions in the calling handler. Recheck authorization at the write. Never cache a successful check as permission for a later operation.

Managed hosts explicitly merge `api.session_routes()` for session management and `api.recovery_routes()?` for password-confirmed backup-code regeneration and two-factor disable. Merge these relative routers before applying host cookie translation. Disabling two-factor rotates the session and invalidates other sessions. The existing managed builder adds neither route group by default.

[Contents](../../../README.md) · [Upstream API](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/concepts/api.mdx)
