# Organization review for Better Auth 1.7.32

The standalone router reads settings from the registered plugin. An example
with interactive creation and deletion enabled for secondary organizations
is shown below.

```rust
use ferris_auth::plugins::{organization_with, OrganizationOptions};

let plugin = organization_with(OrganizationOptions {
    teams: true,
    allow_user_to_create_organization: true,
    disable_organization_deletion: false,
    organization_limit: Some(4),
    membership_limit: 100,
    default_team: true,
});
let builder = ferris_auth::Builder::default().plugin(plugin)?;
# Ok::<(), std::io::Error>(())
```

The existing `organization(teams)` registration keeps creation and deletion
off. The standalone router requires an eligible session with a current
membership. The host-managed router does not mount these endpoints.

* Creation uses the session owner, ignores a supplied user ID, and inserts
  the organization and owner in one transaction. Teams can add a default
  team and seat. The active organization changes unless the request sets
  `keepCurrentActiveOrganization`. The current profile has no active team.
* The current owner or administrator may update name, slug, logo and JSON
  metadata. Slugs use lowercase ASCII letters, digits and hyphens. Logos
  require HTTPS and no embedded credentials.
* Only the current owner may delete the active organization. The installation
  owner organization cannot be deleted. A successful deletion invalidates
  that tenant's sessions. The upstream nullable active organization behavior
  would conflict with the required membership policy.
* Server code can call `Organization::configured(options).add_member_with`
  after authorizing the operator and resolving the session on the server.
  Use the same settings and adapter as the router. No HTTP add-member route.
  A role must be a single static role. Only owners may grant ownership.
  The user must be human and eligible. A team must belong to the organization.
  The membership and optional seat commit together.

Tests in `packages/ferris-auth/src/auth/identity/tests/lifecycle.rs` and its
member module run with both direct libSQL and SeaORM. The PostgreSQL router
covers creation, duplicate rejection, selection, edit, deletion, session
revocation and preservation of the original tenant. Use a disposable database
as described in the PostgreSQL test.

Remaining differences include callbacks, custom permissions and fields,
multiple roles, invitations, team selection and dynamic limits. No installed
tables, views or application profiles change in this batch.
