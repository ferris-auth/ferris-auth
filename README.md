# Better Auth Rust

Private work in progress targeting Better Auth 1.7.31. Independent Rust authentication on Axum and libSQL. No service, deployment or public registry publishing. See PROGRESS.md before use.

Run cargo test --workspace --locked and cargo run --locked --example parity. The example reads one JSON request per stdin line against a temporary synthetic database. For example

    {"method":"POST","path":"/api/auth/sign-in/username","body":{"username":"sample","password":"offline-fixture-only"}}
    {"method":"GET","path":"/api/auth/get-session"}
    {"method":"POST","path":"/api/auth/sign-out","body":{}}

For comparison use Node 26, Python 3.11+ and the exact versions in tests/reference/package.json. Install packages locally inside tests/reference and run python3 -B tests/compare/run.py at the root. Use RUST_CMD pointing to the absolute compiled parity example for fast repeat runs.

Derived from MIT-licensed Rust components and Better Auth plugin contracts. See LICENSE and LICENSE-BETTER-AUTH.md. The TypeScript implementation is only an offline differential reference.
