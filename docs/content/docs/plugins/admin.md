# Admin

**Standalone administration.** Use the interactive profile with username and organization. Registering the plugin gives nobody an administrative role. Both reads require a current eligible session whose user has role `superadmin`.

GET `/api/auth/admin/list-users?searchField=name&searchValue=Sample` searches by name. Email is the default search field. GET `/api/auth/admin/get-user?id=<user-id>` accepts only the id parameter. Duplicate parameters fail validation.

A missing or expired session returns 401. An authenticated ordinary user gets 403. Virtual users are excluded. Phone fields are placeholders because phone enrollment is disconnected. The published .10 package supports reads. The changes below are on the review branch only.

```rust
use ferris_auth::{Builder, plugins::{admin}};
let builder = Builder::default().plugin(admin()).unwrap();
assert!(builder.plugins().has("admin"));
```

[Native Better Auth 1.7.32 reference](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/admin.mdx)

## Review branch

The standalone plugin also provides human account creation, limited profile and
role changes, password replacement, bans and session management. Managed hosts
keep their own administrative boundaries. Registering the plugin does not
mount these routes in a managed host.

POST `/admin/remove-user` under the auth prefix requires a live superadmin
session and a `userId`. Detach memberships and resolve invitations first.
The operation deletes an ordinary user, their account records and sessions
together. It refuses self-deletion, privileged accounts, virtual identities
and accounts with enabled two-factor authentication.

POST `/admin/impersonate-user` accepts a `userId` for an ordinary member of
the actor's active organization. The target must have no second factor
enabled. The session lasts at most an hour and expires no later than the
administrator session. Two secure, HTTP-only host cookies bind the pair.
The response omits raw session tokens.

Only `/get-session` projects the target. Other protected endpoints reject
the impersonated session. POST `/admin/stop-impersonating` restores the
original eligible administrator session once. Signing out with a valid
pair revokes both sessions. Neither the cookie representation nor the
restricted access policy is identical to upstream.
