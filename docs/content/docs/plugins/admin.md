# Admin

**Read-only administration.** Use the interactive profile with username and organization. Registering the plugin gives nobody an administrative role. Both reads require a current eligible session whose user has role `superadmin`.

GET `/api/auth/admin/list-users?searchField=name&searchValue=Sample` searches by name. Email is the default search field. GET `/api/auth/admin/get-user?id=<user-id>` accepts only the id parameter. Duplicate parameters fail validation.

A missing or expired session returns 401. An authenticated ordinary user gets 403. Virtual users are excluded. Phone fields are placeholders because phone enrollment is disconnected. This release has no administrator write endpoints or impersonation.

```rust
use ferris_auth::{Builder, plugins::{admin}};
let builder = Builder::default().plugin(admin()).unwrap();
assert!(builder.plugins().has("admin"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/admin.mdx)
