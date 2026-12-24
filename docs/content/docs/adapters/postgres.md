# Standalone PostgreSQL

Choose the `postgres` feature on the main package. It enables SeaORM,
SQLx PostgreSQL, Tokio and rustls. The direct libSQL default and the
`sea-orm` feature alone do not pull in a SQLx driver.

Use a dedicated empty database with a trusted public schema. The server
supplies the connection URL. Use a private Unix socket or verified TLS
with server identity verification. Never pass connection options from HTTP.
The pool disables SQLx logging and statement spans. Keep SeaORM debug
printing off throughout the application's feature graph.

```rust
use ferris_auth::{Builder, Config, Postgres, adapters::SeaOrmAdapter, plugins::*};

async fn router(dsn: &str, config: Config) -> std::io::Result<axum::Router> {
    let db = Postgres::connect(dsn, 4).await?;
    Builder::default()
        .adapter(SeaOrmAdapter)
        .plugin(username())?
        .plugin(admin())?
        .plugin(organization(true))?
        .build_postgres(&db, config).await
}
```

Set a trusted HTTPS origin. This example leaves MFA off, so omit the factor
keyring. To enable MFA, register two_factor() and supply a stable, independent
keyring from server configuration before first installation. Never change the
installed profile implicitly. After a successful interactive build, an
operator can explicitly call `db.bootstrap(username, email, password).await`
once using private inputs. There is no public bootstrap endpoint.

Each logical write transaction uses serializable isolation. Conflicts fail
closed. Discard failed work and restart the authorized operation from the
beginning. Never replay only the final write. Standalone installation runs
embedded DDL and verifies a profile fingerprint atomically. An existing
libSQL database cannot be attached to this installer. Managed host routes
still take libSQL. External applications can use the lower-level executor
with a caller-owned SeaORM transaction and the same logging restrictions.

## Verification

Run `cargo test --locked --workspace --all-targets --features ferris-auth/postgres`.
With its dependencies cached and PostgreSQL 18 tools on PATH as a non-root
user, run `python3 -B test/postgres.py` on Unix. It runs the ignored tests
on an isolated temporary cluster with TCP disabled. It needs no existing
server, login or network. See the [HTTP test](../../../../packages/ferris-auth/tests/postgres.rs)
and [schema checks](schema.md).

The fixture tests PostgreSQL 18.7. It does not exercise a production server,
TLS provisioning, live CAPTCHA validation, external messages, or agent login.
MySQL and MariaDB are deferred.
