# Organization review for Better Auth 1.7.32

The standalone router reads settings from the registered plugin. An example
with interactive creation and deletion enabled for secondary organizations
is shown below.

```rust
use ferris_auth::plugins::{organization_with, OrganizationOptions};

let plugin = organization_with(OrganizationOptions {
    teams: true,
    active_teams: false,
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
  `keepCurrentActiveOrganization`. See [active team selection](team-selection.md) for fresh installations.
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

## Invitations

Standalone administrators and owners may invite by normalized email, resend
without changing the original role, and cancel pending invitations. Only
owners can invite another owner. The default pending limit is 100, with a
lifetime of 172800 seconds. No mail is sent. Invites support one role and
optionally one team belonging to the issuer organization.

The current session with a verified matching email can list its unexpired
invitations, get details, reject or accept. Client requests cannot substitute
another email. The inviter must retain authority to grant that role. Acceptance
updates the pending invitation, adds membership and optional seat, and changes
the active organization in one transaction. A failure leaves the grant pending.
Synthetic tests exercise retry, expiry, replay, ignored writes, revoked
inviter authority, and a PostgreSQL router round trip.

From `test/reference`, with the locked JavaScript dependencies installed,
run `node organization-invitations.mjs` to check 24 requests against the
native handler. The separate Rust tests cover corresponding behavior and
additional policy guards. This is not an exhaustive differential test.

Remaining differences include delivery and lifecycle callbacks, custom
permissions and fields, multiple roles, multi-team invites and dynamic limits. The strict profile requires a pre-existing eligible
session and verified email for actionable invitations. No installed application profiles are converted.
