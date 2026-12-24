# API keys

**Scoped key management.** Register once with the desired configurations. An empty list or duplicate configuration fails. Use username, admin and organization for the authenticated management session.

POST `/api/auth/api-key/create` with a name and configId of `user` or `organization`. Include organizationId for the latter. Capture the new key once. GET `/api/auth/api-key/list?configId=user` returns metadata. POST `/api/auth/api-key/delete` with keyId and configId. Both configurations passed create, list, delete and empty relist in the offline fixture.

List pages with `limit` and `offset` as nonnegative integers. The response
includes the total for the same configuration and active scope, even when
a page is empty. Use `sortBy` with `id`, `name`, `createdAt`, `expiresAt` or
`updatedAt`, `requestCount`, `lastRequest` or `remaining`. Set
`sortDirection` to `asc` or `desc`. Null values sort first in ascending
order and last in descending order.

Keep `verify_key` server-side. Tests check the organization, configuration and workspace read permission, and deny write or cross-tenant use. The local key_scope table carries additional authorization state. Key management does not grant an interactive session.

A server-set finite `remaining` budget is debited together with the rate counter on acceptance. A denied request spends neither. The default profile rejects automatic refill and browser-supplied budgets.

```rust
use ferris_auth::{Builder, plugins::{api_key, KeyConfig}};
let builder = Builder::default().plugin(api_key(vec![KeyConfig::User, KeyConfig::Organization])).unwrap();
assert!(builder.plugins().has("api-key"));
```

## Opt-in server policy

Use `plugins::KeyPolicy` in a trusted handler. Its default disables refill, metadata and temporary user identity. Select the same adapter as the application and pass its `key_compiler()`. Derive the session and organization from trusted state.

```rust
use ferris_auth::plugins::{Issuance, KeyPolicy};
let policy = KeyPolicy { refill: true, metadata: true, ..Default::default() };
let settings = Issuance {
    remaining: Some(1),
    refill: Some((3, 60_000)),
    metadata: Some(serde_json::json!({"environment": "demo"})),
};
```

Call `policy.issue(compiler, db, session, input, settings).await` with authenticated management input. A refill replaces the remaining budget with three units after more than 60 seconds since creation or the last refill. The accepted request consumes one of them. The separate ten-per-day rate limit still applies. The transaction rolls back any refill if acceptance fails.

Use `policy.call` for scoped management reads. Store only public JSON object metadata up to 4,096 encoded bytes. Management requests cannot set budgets or refill settings. Metadata is set at issuance.

Call `policy.verify_api_key(compiler, db, raw, config, org, "workspace", "read").await` once per request. Require a successful result with `valid` equal to true. Internal storage failures return an error. Keep raw keys out of logs and responses.

For user keys only, a host can explicitly set `user_sessions` and call `policy.session` instead of verifying separately. It spends one request and returns a temporary identity for the checked action. It never returns the bearer, creates a session row or sets a cookie. This is a server call, with no automatic API-key header authentication.

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/api-key/index.mdx)
