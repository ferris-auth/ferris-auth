# Local setup

Choose the latest published prerelease under Releases in the ferris-auth/ferris-auth GitHub repository. Confirm its version on crates.io and copy its exact `cargo add` command. This installs the `ferris-auth` facade. Import it as `ferris_auth`.

For source builds, use the Rust version declared in the workspace Cargo.toml or newer, Cargo and a native C toolchain. Use a fresh, dedicated libSQL database for evaluation.

## Check the build

```sh
cargo test --workspace --locked --all-targets
```

## Register the interactive profile

```rust
use ferris_auth::{Builder, plugins::{username, admin, organization}};
let builder = Builder::default()
    .plugin(username()).unwrap()
    .plugin(admin()).unwrap()
    .plugin(organization(false)).unwrap();
```

The example checks registration. For an application, propagate each error and call builder.build with a shared libSQL database and Config. Use the exact allowed browser origin. Supply a factor keyring only when enabling two-factor.

The result is an Axum router. Another framework needs an adapter for requests, responses and cookies. There is no automatic database migration.
