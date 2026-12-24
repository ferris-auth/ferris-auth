<p align="center">
  <a href="https://ferris-auth.github.io/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/website/static/assets/wheel/dark.svg">
      <img src="docs/website/static/assets/wheel/light.svg" width="288" alt="Ferris Auth rusty Ferris wheel">
    </picture>
  </a>
</p>

<h1 align="center"><a href="https://ferris-auth.github.io/">Ferris Auth</a></h1>

**[Documentation](https://ferris-auth.github.io/docs/)** · [Quickstart](https://ferris-auth.github.io/docs/setup/) · [crates.io](https://crates.io/crates/ferris-auth) · [Release](https://github.com/ferris-auth/ferris-auth/releases/tag/v1.7.32-rust.10)

Rust authentication for Axum with libSQL or optional [PostgreSQL](docs/content/docs/adapters/postgres.md). Requires Rust 1.94.0 or newer.

Ferris Auth is an independent Rust implementation inspired by Better Auth.
It is not affiliated with or endorsed by Better Auth, the Rust Project, or the Rust Foundation.

## Plugin and feature support

This table describes **1.7.32-rust.10**, targeting [Better Auth 1.7.32](https://github.com/better-auth/better-auth/releases/tag/v1.7.32).

| Feature | Released support |
| --- | --- |
| Axum, libSQL, PostgreSQL | **Supported.** Direct libSQL or explicit SeaORM. PostgreSQL requires the `postgres` feature. |
| Username, Admin | **Partial.** Username sessions and administrator reads. Public sign-up and admin writes are outside this release. |
| Organizations and Teams | **Partial.** Membership reads and selected team and member operations. No client organization creation, invitation delivery or active-organization switching. |
| Two-factor, Passkey | **Partial.** TOTP, recovery codes and WebAuthn through Ferris ceremony routes. Standard upstream passkey routes and discoverable sign-in are outside this release. |
| Last Login Method, Captcha | **Partial.** A cookie hint and optional Turnstile on supported sign-in routes. |
| API Key | **Partial.** Scoped user and organization keys with finite budgets. Automatic refill and key-backed identities are outside this release. |
| JWT, OAuth Provider, MCP | **Partial.** Opt-in SeaORM profiles with Ed25519/JWKS, PKCE for pre-registered clients and stateless JSON MCP. Refresh, dynamic client registration and streaming are outside this release. |
| Phone Number, Agent Auth, SSO, SCIM | **Not ported.** Phone OTP is a standalone helper. |
| Sign-in and sessions | **Not ported.** Anonymous, Custom Session, Email OTP, Generic OAuth, Magic Link, Multi Session, OAuth Popup, OAuth Proxy, One Tap, Sign In With Ethereum. |
| Tokens and devices | **Not ported.** Bearer, Device Authorization, CIMD, One-Time Token. |
| Utilities and clients | **Not ported.** Have I Been Pwned, i18n, OpenAPI, Test Utils, Electron, Expo. |
| Payments and integrations | **Not ported.** Autumn, Commet, Creem, Dodo Payments, Polar, Stripe, Dub. [Upstream catalog](https://better-auth.com/docs/plugins) |

**Review only.** Expanded admin and team management, additional factor operations, discoverable passkeys, API-key refills and further JWT/OAuth/MCP behavior. See [release limits](docs/v1.7.32.md) and [test progress](PROGRESS.md).

## Get started

In your Cargo project, install the published prerelease.

```sh
cargo add ferris-auth@=1.7.32-rust.10
```

From a Ferris Auth source checkout, run the tests and the standalone example.

```sh
cargo test --workspace --locked
cargo run --locked --example quickstart
```

Register plugins explicitly with `Builder::default().plugin(...)`. Use a dedicated database and keyring. libSQL consumers need `libsql = "0.10.0"`. See the [router example](packages/ferris-auth/examples/quickstart.rs), [package map](docs/layout.md) and [plugin guides](docs/README.md#plugin-guides).

Derived from MIT-licensed Rust components and Better Auth plugin contracts. See [LICENSE](LICENSE) and [upstream attribution](LICENSE-BETTER-AUTH.md).
