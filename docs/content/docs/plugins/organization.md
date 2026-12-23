# Organization and teams

**Selected operations.** Pass true for teams or false for organization membership alone. Use username and admin alongside organization for interactive sessions. Changing the schema set on an existing database is rejected.

GET `/api/auth/organization/list` returns organizations for the current user. Use GET `/api/auth/organization/list-teams` for the active organization. POST `/api/auth/organization/create-team` accepts a name and the active organization ID. Other mounted POST suffixes are `update-team`, `add-team-member`, `remove-team-member` and `remove-member`.

An explicit organizationId cannot switch the active tenant. Client organization creation is denied. No public invitation delivery or active-organization switch is provided here. Removing a member invalidates access even if that user later rejoins.

```rust
use better_auth::{Builder, plugins::{organization}};
let builder = Builder::default().plugin(organization(true)).unwrap();
assert!(builder.plugins().has("organization"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/organization.mdx)
