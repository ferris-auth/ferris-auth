# JWT

The opt-in SeaORM profile supports Ed25519 JWTs and a single public
verification key. Activate `jwt()` on an interactive username, admin
and organization profile and supply a provider. Use the same builder with
native libSQL or PostgreSQL.

```rust
use better_auth::{Builder, adapters::SeaOrmAdapter, plugins::*, provider::Service};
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
Keep a clone of the service for that step. It writes public JWKS material and
an external key reference into the native fields. A JavaScript deployment
cannot import signing material from this reference. Startup creates no keys.
Reprovisioning the same binding fails. Automatic key rotation and multiple
simultaneous signers are outside this profile.

## Endpoints

- GET `/api/auth/jwks` returns public EdDSA keys. Requests fail closed on a
  missing, expired or mismatched key record.
- GET `/api/auth/token` requires the configured browser origin and current
  session cookie. The short-lived JWT has the server origin as audience.
- POST `/api/auth/verify` accepts server-to-server JSON containing `token`.
  Verification checks the signature, JWT type, key ID, issuer, audience,
  lifetime, session and current account binding.

The [OAuth and MCP profile](mcp.md) uses a separate access-token type and
resource audience. Neither endpoint accepts the other's token. An offline
signature check alone cannot establish that consent is still valid.

See the [upstream JWT documentation](https://better-auth.com/docs/plugins/jwt).
