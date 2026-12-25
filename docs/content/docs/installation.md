# Installation

From an existing project, let Cargo select a published registry version.

```sh
cargo add ferris-auth
```

For an exact version, use the optional pin in the [crates.io installation guide](../../patch.md#install).

## From source

From the repository root use stable Rust 1.94.0 or newer, Cargo and a native C toolchain for local libSQL. Keep Cargo.lock. The first build needs dependency access unless the Cargo cache is populated.

```sh
cargo run --locked --example quickstart
cargo test --locked --workspace --all-targets
```

The [quickstart source](../../../packages/ferris-auth/examples/quickstart.rs) creates a temporary database and registers username, admin and organization with Teams off. It sends one in-process request and asserts a 200 response containing JSON null. Expect “Anonymous session returned null”. The directory is discarded on exit.

For a cached, offline build add `--offline` to each Cargo command. A missing dependency in that mode means the cache needs filling. No production credentials or running database are required.

## Rust toolchain

All seven crates inherit the same minimum from the workspace. Rust 2024
and async closures require at least Rust 1.85. The locked Linux graph
requires at least 1.89 with default features and 1.94.0 with SeaORM or
PostgreSQL. The common floor covers these profiles together. The CI
runner checks the compiler version and tests each profile with the
committed lockfile on Linux x86-64. This does not guarantee every future
dependency version will support that compiler.

Archive creation uses Cargo 1.100.1 for reproducibility. The publisher
checks the normalized manifest in every archive and the public index.
Earlier packages retain their original metadata.

Next try [sign-in and logout](basic-usage.md).

[Contents](../../README.md) · [Upstream installation](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/installation.mdx)
