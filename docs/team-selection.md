# Active teams

Enable `teams: true` and `active_teams: true` in the
[organization options](organization-review.md) for a fresh interactive
standalone installation. The host-managed builder rejects this setting.
Existing registrations keep active teams off. Neither the default DDL nor
the host installation output changes. A different schema fingerprint
requires a separately reviewed migration for an installed database.

The opt-in profile uses the same plugin fields as the default Teams profile.
Its eligibility view allows a nonempty active team only if a current seat
binds this user to that team in the session's active organization. It retains
the other eligibility checks for revocation, role, ban and second factor.
A trigger clears the active team on seat deletion so rejoining does not
restore an old choice.

* POST `/api/auth/organization/set-active-team` with a team ID. A missing
  `teamId` uses the session selection. An explicit null clears it.
* GET `/api/auth/get-session` returns the current `session.activeTeamId`.
  A disallowed or stale selection invalidates the read.
* GET `/api/auth/organization/list-team-members` can use the selected team
  if no team ID was supplied. A user must hold a seat.
* A change to another organization clears the selection. Creating an
  organization with a default team or accepting an invitation to one team
  selects it together with the organization, in the same transaction.
* The caller cannot delete their own active team. Clear the selection first.

Tests use synthetic accounts and disposable databases. The libSQL suite
covers foreign selections, no seat, direct seat removal, rejoin, a malformed
session binding, the disabled route and incompatible reopen. The PostgreSQL
router covers acceptance, selection, clearing and loss of the seat. Both
paths check byte identity of the default workspace DDL.
