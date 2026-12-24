# Ferris Auth

**1.7.32 · Pre-release**

An independent Rust port of selected Better Auth flows for Axum and libSQL. The version identifies the upstream target. API coverage and response formats differ.

## Start with a session

Register username, admin and organization together. After a successful sign-in, the browser receives a secure session cookie. Read session state from the server and check organization membership before sharing a resource.

## Choose plugins deliberately

The builder starts empty. Enable Teams within organization and register API key configurations explicitly. Two-factor and passkey flows use custom ceremonies. Enable [JWT](jwt.md) and [OAuth with MCP](mcp.md) through the optional SeaORM profile. Phone number and Agent Auth remain unavailable.

[Explore upstream Better Auth](https://github.com/better-auth/better-auth)
