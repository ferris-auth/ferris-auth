# API guide

The [quickstart](../../../../packages/better-auth/examples/quickstart.rs) uses tower ServiceExt to exercise the real Axum router. Send requests from the configured origin. Use JSON for POST bodies and retain cookies in a cookie jar.

| Method and route | Input | Result in the username example |
| --- | --- | --- |
| POST /api/auth/sign-in/username | username and password | Sets the session cookie after successful checks |
| GET /api/auth/get-session | Current cookie if present | User and session, or JSON null when anonymous |
| POST /api/auth/sign-out | Empty JSON object and current cookie | Revokes the session and clears the cookie |

Treat the host-only Secure HttpOnly cookie as private. Browser code should request session state through get-session. Never parse a token from a response body or rely on a last-login hint for authorization.

A missing password and an incorrect password exercise distinct validation and authentication errors. A ban or loss of membership invalidates access even when a browser still holds a cookie. The [parity example](../basic-usage.md) turns missing routes or methods into an unsupported marker. Real clients receive HTTP responses directly.

[Contents](../../../README.md) · [Upstream API](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/concepts/api.mdx)
