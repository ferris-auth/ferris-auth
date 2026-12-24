<p align="center">
  <a href="https://ferris-auth.github.io/">
    <img src="docs/website/static/assets/ferris/ferris.svg" width="288" alt="Ferris Auth home — a rusty crab in a police cap and badge raising one claw">
  </a>
</p>

<h1 align="center"><a href="https://ferris-auth.github.io/">Ferris Auth</a></h1>

<p align="center">
  <a href="https://ferris-auth.github.io/docs/">Documentation</a> ·
  <a href="https://ferris-auth.github.io/docs/setup/">Quickstart</a> ·
  <a href="https://crates.io/crates/ferris-auth">crates.io</a>
</p>

Rust authentication for Axum with libSQL or optional [PostgreSQL](docs/content/docs/adapters/postgres.md).
This prerelease targets Better Auth 1.7.32. Check [supported features](docs/v1.7.32.md)
and [test progress](PROGRESS.md) before adopting it.

Ferris Auth is an independent Rust implementation inspired by Better Auth.
It is not affiliated with or endorsed by Better Auth, the Rust Project, or the Rust Foundation.

Rust 1.94.0 or newer is required. See the [toolchain policy](docs/content/docs/installation.md#rust-toolchain)
and [Cargo installation guide](docs/patch.md).

[JWT](docs/content/docs/plugins/jwt.md) and [OAuth with MCP](docs/content/docs/plugins/mcp.md)
are opt-in [SeaORM](docs/content/docs/adapters/sea-orm.md) profiles.

## Explore the library

[Documentation in this repository](docs/README.md) · [Package map](docs/layout.md) · [Library source](packages/ferris-auth/src/lib.rs)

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
