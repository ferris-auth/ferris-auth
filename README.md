<p align="center">
  <a href="https://ferris-auth.github.io/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/website/static/assets/wheel/dark.svg">
      <img src="docs/website/static/assets/wheel/light.svg" width="288" alt="Ferris Auth rusty Ferris wheel">
    </picture>
  </a>
</p>

<h1 align="center"><a href="https://ferris-auth.github.io/">Ferris Auth</a></h1>

[![Release](https://img.shields.io/github/v/release/ferris-auth/ferris-auth?include_prereleases&sort=semver)](https://github.com/ferris-auth/ferris-auth/releases)
[![Quality gate][gate]][sonar]
[![Coverage][coverage]][sonar]
[![Code smells][smells]][sonar]
[![crates.io](https://img.shields.io/crates/v/ferris-auth?include_prereleases)](https://crates.io/crates/ferris-auth)
[![Rust MSRV](https://img.shields.io/badge/Rust-1.94.0-blue)](Cargo.toml)

[Docs](https://ferris-auth.github.io/docs/) · [Quickstart](https://ferris-auth.github.io/docs/setup/)

Rust authentication for Axum with libSQL or [PostgreSQL](docs/content/docs/adapters/postgres.md).
Ferris Auth is an independent Rust implementation inspired by Better Auth.
It is not affiliated with or endorsed by Better Auth, the Rust Project, or the Rust Foundation.

## Plugin and feature support

Released **1.7.32-rust.10** targets [Better Auth 1.7.32](https://github.com/better-auth/better-auth/releases/tag/v1.7.32).

| Feature | Released support |
| --- | --- |
| Axum, libSQL, PostgreSQL | **Supported.** Direct libSQL or SeaORM. PostgreSQL needs `postgres`. |
| Username, Admin | **Partial.** Username sessions and admin reads. No public sign-up or admin writes. |
| Organizations and Teams | **Partial.** Membership reads and selected team/member operations. No client org creation, invitation delivery or active-org switching. |
| Two-factor, Passkey | **Partial.** TOTP, recovery codes and WebAuthn on Ferris routes. No upstream passkey routes or discoverable sign-in. |
| Last Login Method, Captcha | **Partial.** Cookie hint and opt-in Turnstile on supported sign-in routes. |
| API Key | **Partial.** Scoped user/org keys with finite budgets. No automatic refill or key-backed identities. |
| JWT, OAuth Provider, MCP | **Partial.** Opt-in SeaORM, Ed25519/JWKS, PKCE for pre-registered clients and stateless JSON MCP. No refresh, dynamic registration or streaming. |
| Phone Number, Agent Auth, SSO, SCIM | **Not ported.** Phone OTP has a standalone helper. |
| Sign-in and sessions | **Not ported.** Anonymous, Custom Session, Email OTP, Generic OAuth, Magic Link, Multi Session, OAuth Popup, OAuth Proxy, One Tap, Sign In With Ethereum. |
| Tokens and devices | **Not ported.** Bearer, Device Authorization, CIMD, One-Time Token. |
| Utilities and clients | **Not ported.** Have I Been Pwned, i18n, OpenAPI, Test Utils, Electron, Expo. |
| Payments and integrations | **Not ported.** Autumn, Commet, Creem, Dodo Payments, Polar, Stripe, Dub. [Upstream catalog](https://better-auth.com/docs/plugins) |

**Review only.** Expanded admin/teams, factor operations, discoverable passkeys, API-key refill and JWT/OAuth/MCP. [Limits](docs/v1.7.32.md) · [Progress](PROGRESS.md)

## Get started

```sh
cargo add ferris-auth@=1.7.32-rust.10
```

Register plugins with `Builder::default().plugin(...)`. Use a dedicated database and keyring. libSQL consumers need `libsql = "0.10.0"`.
[Source guide](docs/README.md) · [Router example](packages/ferris-auth/examples/quickstart.rs)

Derived from MIT-licensed Rust components and Better Auth plugin contracts. See [LICENSE](LICENSE) and [upstream attribution](LICENSE-BETTER-AUTH.md).

[sonar]: https://sonarcloud.io/summary/new_code?id=ferris-auth_ferris-auth
[gate]: https://sonarcloud.io/api/project_badges/measure?project=ferris-auth_ferris-auth&metric=alert_status
[coverage]: https://sonarcloud.io/api/project_badges/measure?project=ferris-auth_ferris-auth&metric=coverage
[smells]: https://sonarcloud.io/api/project_badges/measure?project=ferris-auth_ferris-auth&metric=code_smells
