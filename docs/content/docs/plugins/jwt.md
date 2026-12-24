# JWT

## Managed provider

The SeaORM provider uses one Ed25519 signer. Activate `jwt()` on an interactive username, admin
and organization profile and supply a provider. Use the same builder with
native libSQL or PostgreSQL.

```rust
use ferris_auth::{Builder, adapters::SeaOrmAdapter, plugins::*, provider::Service};
fn configure(origin: &str, kid: &str, seed: &[u8; 32]) -> std::io::Result<Builder> {
    let service = Service::new(origin, kid, seed)?;
    Builder::default().adapter(SeaOrmAdapter)
        .plugin(username())?.plugin(admin())?.plugin(organization(true))?
        .plugin(jwt())?.provider(service)
}
```

Supply a canonical HTTPS origin, a unique UUIDv7 key ID and a dedicated
32-byte Ed25519 seed from server-only storage. Never use a browser session,
client secret or another issuer's key. A separate, authorized operator calls
`service.provision(&connection).await` once after schema installation.
This stores a public key and external key reference. A JavaScript deployment
cannot import signing material from this reference. Startup creates no keys.
Reprovisioning the same binding fails. This profile has no automatic rotation.

## Provider endpoints

- GET `/api/auth/jwks` returns public EdDSA keys. Requests fail closed on a
  missing, expired or mismatched key record.
- GET `/api/auth/token` requires the configured browser origin and current
  session cookie. The short-lived JWT has the server origin as audience.

Call `service.verify_session_token(&source, raw).await` on the server.
It checks signature, JWT type, key ID, issuer, audience, lifetime,
session and current account binding.

The [OAuth and MCP profile](mcp.md) uses a separate access-token type and
resource audience. An offline
signature check alone cannot establish that consent is still valid.

## Independent session tokens

With the `sea-orm` feature, use `plugins::jwt::JwtOptions::new(base)`.
The issuer and audience default to the supplied base URL. Set `lifetime`
(default 900 seconds), `rotation` (optional seconds) and `grace`
(default 30 days). Keep this authority separate from the provider.
Use a distinct route prefix when mounting both.

- `Jwt::new(options)` creates one process-local Ed25519 signer. Clones share
  rotations. Restarting loses these keys.
- `StoredJwt::new(options, keyring_json)` uses a dedicated server keyring
  with the same configuration format as the factor keyring. Use fresh keys
  and one session authority per database. After installing the JWKS schema,
  explicitly call `initialize(&connection).await` once. Keep old wrapping
  keys available through rotation and grace.

Stored keys use UUIDv7 IDs and encrypted seeds in the existing JWKS table.
This Rust storage format is separate from upstream JavaScript key encryption.
The service reads current rows on each operation. It rotates expired keys
on use. Call `rotate` to rotate early. Retired public keys stay available
through grace. Shorter grace than the token lifetime can invalidate tokens early.

## Session routes and server calls

`router()` exposes only GET `/jwks`. To add GET `/token`, explicitly use
`session_router(browser_origin, resolve)`. For stored keys pass a connection
factory first to either router. The resolver receives a cookie digest and
must check the live session on each request. Return `SessionClaims` with a
subject and only the user fields safe to disclose. No session response
automatically gains a token header.

Call `sign_jwt` and `verify_jwt` only in trusted server code. Stored methods
take a connection first and are asynchronous. Verification returns claims
or `None` and checks the key ID, EdDSA signature, issuer, audience, subject
and time bounds. Only Ed25519 is supported. A signed session token alone
does not prove current authorization.

See the [upstream JWT documentation](https://better-auth.com/docs/plugins/jwt).
