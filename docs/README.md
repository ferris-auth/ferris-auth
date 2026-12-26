# Ferris Auth reader

**1.7.32 pre-release.** The [expanded SeaORM adapter](content/docs/adapters/sea-orm.md) covers plugin queries and native PostgreSQL statements. Standalone routers support [PostgreSQL](content/docs/adapters/postgres.md) and libSQL. See [native field checks](content/docs/adapters/schema.md).

 [Changes and limits](v1.7.32.md) cover the API key quota, last-login hint and TOTP issuer. Factor and passkey ceremonies use Rust-specific routes. JWT, OAuth and MCP support one opt-in [authorization-code profile](content/docs/plugins/mcp.md). Agent Auth stays unavailable. [Previous preview](v1.7.31.md)

Start with [a local sign-in](content/docs/basic-usage.md) to see the session lifecycle in one process. Nothing listens on a network port.

| Goal | Read |
| --- | --- |
| Decide whether the port fits | [Introduction](content/docs/introduction.md) · [Release limits](v1.7.32.md) |
| Build and run Rust | [Installation](content/docs/installation.md) · [Router example](../packages/ferris-auth/examples/quickstart.rs) |
| Choose a database adapter | [SeaORM](content/docs/adapters/sea-orm.md) |
| Understand registration and storage | [Architecture and database](content/docs/concepts/database.md) · [Source map](layout.md) |
| Exercise an API | [Basic usage](content/docs/basic-usage.md) · [API guide](content/docs/concepts/api.md) · [Official client](content/docs/concepts/client.md) |
| Compare implementations | [Test progress](../PROGRESS.md) · [Reference harness](../test/reference/package.json) |

These pages follow the [Better Auth v1.7.32 documentation tree](https://github.com/better-auth/better-auth/tree/v1.7.32/docs/content/docs) in Markdown. Upstream is MIT licensed. See [attribution](../LICENSE-BETTER-AUTH.md) and [Rust license](../LICENSE). No documentation site or JavaScript runtime is required to read them.

## Plugin guides

* [Username](content/docs/plugins/username.md) · [Admin](content/docs/plugins/admin.md) · [Organization and Teams](content/docs/plugins/organization.md)
* [Two-factor](content/docs/plugins/2fa.md) · [Passkey](content/docs/plugins/passkey.md) · [Last Login Method](content/docs/plugins/last-login-method.md) · [API key](content/docs/plugins/api-key/index.md)
* SeaORM protocol profile — [JWT](content/docs/plugins/jwt.md) · [OAuth and MCP](content/docs/plugins/mcp.md)
* Outside active registration — [Phone number](content/docs/plugins/phone-number.md) · [Agent Auth](content/docs/plugins/agent-auth.md)

[Manual patch builds](patch.md)
