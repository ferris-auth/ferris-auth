# Session API

Using JavaScript? Start with the [official Better Auth client](../../content/docs/concepts/client.md).

Use the configured browser origin and JSON requests. Let the browser manage the secure HttpOnly cookie.

## Sign in

POST `/api/auth/sign-in/username` with username and password. Include a factor code or challenge response when required. A successful authentication issues a cookie. The JSON body omits the session token.

## Read the session

GET `/api/auth/get-session` returns user and session data or JSON null for anonymous access. Losing membership or receiving a ban invalidates access under the strict profile.

## Sign out

POST `/api/auth/sign-out` with an empty JSON object and the current cookie. This revokes the session and clears the browser cookie.
