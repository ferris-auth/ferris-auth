# Ferris Auth

Minimum supported Rust version (MSRV) for this source tree is 1.94.0. See the [toolchain policy](docs/content/docs/installation.md#rust-toolchain).

[JWT](docs/content/docs/plugins/jwt.md) and [OAuth with MCP](docs/content/docs/plugins/mcp.md) are opt-in SeaORM profiles.

**[Read the Rust documentation](docs/README.md)** · [Quickstart](docs/content/docs/installation.md) · [SeaORM adapter](docs/content/docs/adapters/sea-orm.md)

[v1.7.32 pre-release scope and limitations](docs/v1.7.32.md)
See the [package map](docs/layout.md), [test progress](PROGRESS.md) and [main library](packages/ferris-auth/src/lib.rs).
Work in progress targeting Better Auth 1.7.32. Independent Rust authentication on Axum with libSQL or optional [PostgreSQL](docs/content/docs/adapters/postgres.md). See [Cargo installation and prereleases](docs/patch.md) for crates.io and the previous registry. See PROGRESS.md before use.

Run cargo test --workspace --locked and cargo run --locked --example parity. The example reads one JSON request per stdin line against a temporary synthetic database. For example

    {"method":"POST","path":"/api/auth/sign-in/username","body":{"username":"sample","password":"offline-fixture-only"}}
    {"method":"GET","path":"/api/auth/get-session"}
    {"method":"POST","path":"/api/auth/sign-out","body":{}}

For comparison use Node 26, Python 3.11+ and the exact versions in test/reference/package.json. Run npm ci --ignore-scripts inside test/reference, generate surface.json there with node surface.mjs and run python3 -B test/compare/run.py at the root. Use RUST_CMD pointing to the absolute compiled parity example for fast repeat runs.

Derived from MIT-licensed Rust components and Better Auth plugin contracts. See LICENSE and LICENSE-BETTER-AUTH.md. The TypeScript implementation is only an offline differential reference.

Use Builder::default().plugin(...) to register the desired plugins in order, then call build with a dedicated database and Config. See [the runnable example](packages/ferris-auth/examples/parity.rs). No plugins are registered by default. Enabling two-factor requires an application-specific keyring. Never share databases, session cookies or encryption keys between applications.

### Upgrading libSQL consumers

When using this source revision, align application and test dependencies on
`libsql = "0.10.0"` before passing a database or connection into the library.
The 0.9 and 0.10 types are distinct. Keep existing database files and keyrings.
The schema marker, Argon2id password records, encrypted TOTP records and
unpadded base64url digests retain their previous formats. The workspace tests
include synthetic records produced with the earlier dependencies.
