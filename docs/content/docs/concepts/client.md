# Better Auth client

Use the official Better Auth JavaScript client with a Ferris Auth router. Keep the Rust backend as the session issuer. The examples use the vanilla client from Better Auth 1.7.32.

```sh
npm install better-auth@1.7.32
```

## Browser sign-in and sessions

Register username, admin and organization. Serve the app and standalone Ferris router at the same HTTPS origin. Set Config.origin to that origin and baseURL to the full public auth mount. A reverse proxy must preserve the public Host and the browser's Fetch Metadata headers.

Use Ferris 1.7.32-rust.13 or later for this same-origin setup. Ferris .12 still requires Origin on every auth request. On .12, use HTTPS app and auth subdomains on the same site, configure the app origin, and point baseURL at the auth host.

```js
import { createAuthClient } from "better-auth/client";
import { usernameClient } from "better-auth/client/plugins";
export const authClient = createAuthClient({
  baseURL: "https://app.example.com/api/auth",
  plugins: [usernameClient()],
  fetchOptions: { credentials: "include" },
});
export async function signIn(username, password) {
  const { data, error } = await authClient.signIn.username({ username, password });
  if (error) throw new Error(error.message);
  if (data?.twoFactorRedirect) return { requiresFactor: true };
  return authClient.getSession();
}
```

Keep the browser-managed Secure HttpOnly cookie. The fix allows same-origin browser GET session reads without Origin. Sign-in, sign-out and trusted API-key requests still require it. Call getSession to read the current account and signOut to revoke the session and clear the cookie. A challenge response means the app must complete its configured factor flow before treating the user as signed in. This example covers username login and the session lifecycle. It leaves factor and passkey ceremonies to their route guides.

## Scoped request header from a trusted server

Ferris can accept x-api-key on getSession when the standalone builder opts in with api_key_request_sessions. Register the user key configuration and bind the option to an existing UUIDv7 organization. Use an eligible user key scoped to workspace read in that organization. The managed router does not support this option. Send the exact configured Origin from trusted server code.

```js
import { createAuthClient } from "better-auth/client";
export async function readKeyIdentity() {
  const key = process.env.FERRIS_API_KEY;
  if (!key) throw new Error("Set FERRIS_API_KEY in server-only configuration");
  const client = createAuthClient({
    baseURL: "https://app.example.com/api/auth",
    fetchOptions: { credentials: "omit" },
  });
  return client.getSession({
    fetchOptions: { headers: { "x-api-key": key, Origin: "https://app.example.com" } },
  });
}
```

Keep the key and the response server-side. The returned session-shaped data can contain the same key and exists only for that request. Ferris sets no cookie and creates no session row. The optional organization list returns only the bound organization. Never send a session cookie or Authorization header on the same key request. Key management is separate. If you use the official apiKeyClient from @better-auth/api-key/client for supported management methods, keep the browser's management session cookie.

## Bearer tokens

Ferris 1.7.32-rust.12 lacks the upstream Bearer session plugin and does not issue set-auth-token for interactive sessions. The Better Auth client's Bearer fetch option cannot turn a Ferris cookie session into header authentication. OAuth access tokens use Authorization: Bearer on their configured resource, such as [MCP](../plugins/mcp.md).

[Official Better Auth client guide](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/concepts/client.mdx) · [Official Bearer plugin](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/bearer.mdx)
