# Better Auth Rust

**1.7.31 · Pre-release**

An independent Rust port of selected Better Auth flows for Axum and libSQL. The version identifies the upstream target. API coverage and response formats differ.

## Start with a session

Register username, admin and organization together. After a successful sign-in, the browser receives a secure session cookie. Read session state from the server and check organization membership before sharing a resource.

## Choose plugins deliberately

The builder starts empty. Enable Teams within organization and register API key configurations explicitly. Two-factor and passkey flows use custom ceremonies. Phone number, JWT, MCP and Agent Auth are unavailable as active plugins in this release.

[Explore upstream Better Auth](https://github.com/better-auth/better-auth)
