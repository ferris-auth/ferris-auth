# Basic usage

Run all four requests in the same process so the example can retain its cookie. Use the synthetic account below only in this disposable runner.

```sh
cargo run --locked --example parity <<'JSON'
{"method":"POST","path":"/api/auth/sign-in/username","body":{"username":"sample","password":"offline-fixture-only"}}
{"method":"GET","path":"/api/auth/get-session"}
{"method":"POST","path":"/api/auth/sign-out","body":{}}
{"method":"GET","path":"/api/auth/get-session"}
JSON
```

Look for cookieSet after sign-in, a user and session on the first read, cookieCleared on logout and a null body on the final read. The [runner](../../../packages/ferris-auth/examples/parity.rs) supplies Origin and masks sensitive fields. Its envelope is test output.

To check membership loss, insert `{"action":"leave"}` immediately after sign-in. The next read must no longer return a session. This action edits only the fixture. It is unavailable over HTTP.

[Contents](../../README.md) · [API guide](concepts/api.md) · [Upstream usage](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/basic-usage.mdx)
