# Standalone API-key request sessions

A standalone service may opt in to a Better Auth 1.7.32-style user
projection on GET `/api/auth/get-session`. Register the user API-key
and organization plugins, then add the trusted builder option.

```rust
use ferris_auth::ApiKeyRequestSessions;

let builder = builder.api_key_request_sessions(ApiKeyRequestSessions {
    organization_id: trusted_organization_id,
    allow_organization_list: false,
});
```

Use the ID of the organization this router is authorized to serve.
Turning on `allow_organization_list` also permits GET
`/api/auth/organization/list` for that organization. The setting
defaults to off and is rejected by the managed builder.

For these routes, a single `X-API-Key` header selects key
authentication. Invalid or duplicate key headers end the request. A key
header combined with Authorization or a browser-session cookie is
rejected before any quota debit. Unrelated cookies are allowed. A successful
read checks current issuer eligibility and commits one quota debit.
No session row or cookie is created. Other routes keep their regular
authentication.

The get-session response contains the same key supplied in the header,
as in the pinned upstream plugin. Treat that response as a credential.
Send it over HTTPS, exclude headers and response bodies from logs,
and keep the response out of caches. Ferris's default browser cookie
reader cannot consume that key. The token-free server-side
`KeyPolicy::session` API is separate.

Ferris requires a workspace read grant and a tenant-bound user key with
an explicit expiry. Upstream also allows unbound keys, returns all the
user's organizations, and can project a default expiry for keys with
no expiry. Upstream can populate the session hook outside this route
set. Those behaviors remain outside this opt-in profile. The issuer
lookup and revocation rules are unchanged.
