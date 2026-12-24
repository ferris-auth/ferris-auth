# Introduction

Better Auth Rust builds an Axum router around libSQL or [PostgreSQL](adapters/postgres.md). Your process chooses the plugins and supplies the allowed browser origin. Each application owns its database, session cookies and encryption keys.

The version number identifies the upstream target. This pre-release implements selected flows. For example, username sign-in works, but an application expecting a session token in response JSON will need a cookie-aware client. The strict profile checks membership again when reading a session.

Start with a disposable database and the [installation guide](installation.md). Before adopting any endpoint, check the [tested differences](../../v1.7.32.md). Do not point this build at an existing identity store.

[Contents](../../README.md) · [Upstream introduction](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/introduction.mdx)
