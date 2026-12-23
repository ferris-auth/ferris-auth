# API keys

**Scoped key management.** Register once with the desired configurations. An empty list or duplicate configuration fails. Use username, admin and organization for the authenticated management session.

POST `/api/auth/api-key/create` with a name and configId of `user` or `organization`. Include organizationId for the latter. Capture the new key once. GET `/api/auth/api-key/list?configId=user` returns metadata. POST `/api/auth/api-key/delete` with keyId and configId. Both configurations passed create, list, delete and empty relist in the offline fixture.

Keep `verify_key` server-side. Tests check the organization, configuration and workspace read permission, and deny write or cross-tenant use. The local key_scope table carries additional authorization state. Key management does not grant an interactive session.

A server-set finite `remaining` budget is debited together with the rate counter on acceptance. A denied request spends neither. Browser-supplied budgets and automatic refills are unsupported.

```rust
use better_auth::{Builder, plugins::{api_key, KeyConfig}};
let builder = Builder::default().plugin(api_key(vec![KeyConfig::User, KeyConfig::Organization])).unwrap();
assert!(builder.plugins().has("api-key"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/api-key/index.mdx)
