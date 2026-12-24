# OAuth and MCP

Compile the `sea-orm` feature and select `SeaOrmAdapter` explicitly.
On the interactive profile register [JWT](jwt.md), then `mcp()`.
That factory supplies the OAuth provider. To omit the MCP resource use
`oauth_provider()` instead and leave out the tool. The registry rejects
both providers together and rejects either one without JWT.

## Configure a read-only tool

The host supplies its own policy and read implementation. For example,
a synthetic tool could return the number of items in a test account.

```rust
use ferris_auth::provider::{Service, Tool};
fn resource(key: Service) -> std::io::Result<Service> {
    key.client("fixture-client", "https://client.example.test/callback",
        "https://issuer.example.test/mcp", "mcp:read",
        |actor| actor.home && actor.role == "owner")?
        .organization_claim("org_id")?
        .targeted_revocation()
        .with_tool(Tool {
            name: "example.summary",
            description: "Read the fixture count",
            run: |_, _| Box::pin(async { Some(serde_json::json!({"count": 1})) }),
        })
}
```

Pass this service to `Builder::provider` on the issuer origin. Use the
[explicit provisioning step](jwt.md) to enroll one public client and
resource. No client is trusted by default. Keep keys, issuers and browser
sessions independent. The permit callback receives a freshly resolved
account. Use the supplied transaction for resource reads and scope all
queries to the permitted organization.

## Authorization code flow

1. Discover the resource at `/.well-known/oauth-protected-resource/mcp`
   and issuer at `/.well-known/oauth-authorization-server/api/auth`.
2. Navigate to `/api/auth/oauth2/authorize` with client_id, redirect_uri,
   response_type=code, resource, scope, state, code_challenge and
   code_challenge_method=S256. Use the exact registered HTTPS redirect.
   Sign in via the application's normal login, then return and resume.
3. Confirm or deny in the issuer's HTML form. Its single-use approval binds
   the session, client and organization. A 303 redirect returns the state,
   issuer and a one-minute authorization code on approval.
4. Exchange the code from the client backend using a form POST to
   `/api/auth/oauth2/token` with grant_type=authorization_code, client_id,
   redirect_uri, resource, code and code_verifier. Validate state and issuer.
5. POST JSON-RPC to `/mcp` with Bearer authorization and MCP-Protocol-Version
   2025-11-25. Each request rechecks the key, audience, client, current
   membership, role, consent, token record and active session.

## Boundaries

The supported transport is stateless JSON over HTTP. It handles initialize,
the initialized notification, ping, tools/list and one argument-free
tools/call. Access tokens use EdDSA, at+jwt, one audience, mcp:read and
a five-minute lifetime. Dynamic registration, refresh, DPoP, CIMD, other
grants, SSE and arbitrary tools are unsupported.

Targeted revocation is an optional application extension. POST client_id
and token as form fields to `/api/auth/oauth2/revoke` with an optional
access_token hint. Success returns an empty 200, including retries. Other
grants remain usable. Without the extension signed-token revocation returns
unsupported_token_type. Offline JWKS verification cannot observe disconnects.

See [upstream MCP](https://better-auth.com/docs/plugins/mcp) and the
[OAuth provider](https://better-auth.com/docs/plugins/oauth-provider).
