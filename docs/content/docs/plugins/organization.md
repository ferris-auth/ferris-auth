# Organization and Teams

The standalone plugin uses the current authenticated session to determine
the actor. Register username and admin with organization for interactive
sessions. The host-managed identity router leaves team and tenant operations
to its host. The following API describes the review branch.

```rust
use ferris_auth::{Builder, plugins::{organization_with, OrganizationOptions}};

let settings = OrganizationOptions {
    teams: true,
    maximum_teams: Some(10),
    maximum_members_per_team: Some(25),
    ..Default::default()
};
let builder = Builder::default().plugin(organization_with(settings)).unwrap();
assert!(builder.plugins().teams());
```

## Routes

Use the prefix `/api/auth/organization/`. These operations require an eligible
session, including any second factor, and current membership. A request
body cannot overwrite the operator's role or select a different tenant
for a write. Use `set-active` to select an organization you belong to.

| Operation | Route suffixes |
| --- | --- |
| Read organizations | GET `list`, `get-organization`, `get-full-organization` |
| Manage organizations | POST `create`, `update`, `delete`, `check-slug`, `set-active`, `leave` |
| Read members | GET `get-active-member`, `get-active-member-role`, `list-members` |
| Check or change access | POST `has-permission`, `update-member-role`, `remove-member` |
| Read invitations | GET `list-invitations`, `list-user-invitations`, `get-invitation` |
| Manage invitations | POST `invite-member`, `cancel-invitation`, `accept-invitation`, `reject-invitation` |
| Read teams | GET `list-teams`, `list-user-teams`, `list-team-members` |
| Manage teams | POST `create-team`, `update-team`, `remove-team`, `add-team-member`, `remove-team-member` |
| Select a team on an opted-in profile | POST `set-active-team` |

Direct member creation is server-only. See [organization options and
policy differences](../../../organization-review.md). Interactive creation,
deletion and [active teams](../../../team-selection.md) are opt-in.
Invitations require a verified recipient email. Delivery is separate.

## Team limits

`maximum_teams` and `maximum_members_per_team` default to no cap.
The limits apply within the write transaction. Adding an existing member
to a full team returns the existing seat. An invitation does not reserve
space. Acceptance rechecks capacity and rolls back if full. Removal of the
last team is forbidden unless `allow_removing_all_teams` is true. Removing
a nonexistent seat returns `USER_IS_NOT_A_MEMBER_OF_THE_TEAM`.

Standalone team names remain unique within a tenant, with ASCII case
folding. The native plugin can accept duplicate names. Host-managed
installations retain their own policy. The strict role model supports
one role per membership, static limits and the built-in permission map.
Custom role sets, hook callbacks and multi-team invitations remain outside
this implementation.

[Better Auth 1.7.32 organization plugin](https://github.com/better-auth/better-auth/blob/v1.7.32/docs/content/docs/plugins/organization.mdx)
