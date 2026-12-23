# Installation

From the repository root use stable Rust with edition 2024 support, Cargo and a native C toolchain for local libSQL. Keep Cargo.lock. The first build needs dependency access unless the Cargo cache is populated.

```sh
cargo run --locked --example quickstart
cargo test --locked --workspace --all-targets
```

The [quickstart source](../../../packages/better-auth/examples/quickstart.rs) creates a temporary database and registers username, admin and organization with Teams off. It sends one in-process request and asserts a 200 response containing JSON null. Expect “Anonymous session returned null”. The directory is discarded on exit.

For a cached, offline build add `--offline` to each Cargo command. A missing dependency in that mode means the cache needs filling. No production credentials or running database are required.

Next try [sign-in and logout](basic-usage.md). To use the library in another project, follow the [public Cargo registry instructions](../../patch.md#install).

[Contents](../../README.md) · [Upstream installation](https://github.com/better-auth/better-auth/blob/v1.7.31/docs/content/docs/installation.mdx)
