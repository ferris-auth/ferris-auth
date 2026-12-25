mod sql;
use auth_core::storage::org::Op::{self, *};
use libsql::{Result, Value, params};
macro_rules! bind {
    ($sql:expr, $($arg:expr),+ $(,)?) => {
        Ok(($sql.into(),params![$($arg),+].into_iter().collect::<Result<Vec<_>>>()?))
    }
}
mod lifecycle;
mod invites;
pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Invite(task) => invites::build(task),
        Lifecycle(task) => lifecycle::build(task),
        Invitations(org, teams) => {
            let team = if teams { ",teamId" } else { "" };
            bind!(format!("SELECT id,email,role,status,inviterId,createdAt,expiresAt{team} FROM invitation WHERE organizationId=? ORDER BY id"), org)
        }
        SetRole(id,org,role) => bind!(
            "UPDATE member SET role=? WHERE id=? AND organizationId=?",role,id,org
        ),
        SwitchOrg {session,user,from,to,teams,at} => {
            let reset = if teams && from != to {",activeTeamId=NULL"} else {""};
            bind!(format!("UPDATE session SET activeOrganizationId=?,updatedAt=?{reset}
                WHERE id=? AND userId=? AND activeOrganizationId=?"), to, at, session, user, from)
        }
        Actor(session, t) => bind!(sql::ACTOR, session, t),
        Role(user, org) => bind!(sql::ROLE, user, org),
        Members(org, one, user) => bind!(sql::MEMBERS, org, one as i64, user),
        TeamMembers(team, org) => bind!(sql::TEAM_MEMBERS, team, org),
        Organizations(user) => bind!(sql::ORGANIZATIONS, user),
        Target(org, id) if id.contains('@') => {
            bind!(format!("{}u.email=?", sql::TARGET), org, id.to_ascii_lowercase())
        }
        Target(org, id) => bind!(format!("{}m.id=?", sql::TARGET), org, id),
        UserTeams(org, user) => bind!(
            "SELECT t.id,t.name,t.createdAt,t.updatedAt FROM team t JOIN teamMember m ON t.id=m.teamId WHERE t.organizationId=? AND m.userId=? ORDER BY t.id",
            org,
            user
        ),
        DetachInvites(team, org) => bind!(
            "UPDATE invitation SET teamId=NULL WHERE teamId=? AND organizationId=? AND status='pending'",
            team,
            org
        ),
        DetachSessions(team, org) => bind!(
            "UPDATE session SET activeTeamId=NULL WHERE activeTeamId=? AND activeOrganizationId=?",
            team,
            org
        ),
        DropSeats(team) => bind!("DELETE FROM teamMember WHERE teamId=?", team),
        DropTeam(team, org) => bind!("DELETE FROM team WHERE id=? AND organizationId=?", team, org),
        ClearTeams(user, org) => bind!(sql::CLEAR_TEAMS, user, org),
        ClearSessions(user, org) => bind!(sql::CLEAR_SESSIONS, user, org),
        Remove(id, org) => bind!(sql::REMOVE, id, org),
        Owner(user) => bind!(sql::OWNER, user),
        Slug(slug) => bind!(sql::SLUG, slug),
        Create(id, name, slug, t) => bind!(sql::CREATE, id, name, slug, t),
        AddOwner(id, org, user, t) => bind!(sql::ADD_OWNER, id, org, user, t),
        Rename(name, t, team, org) => bind!(sql::RENAME, name, t, team, org),
        Created(team) => bind!(sql::CREATED, team),
        Member(org, user) => bind!(sql::MEMBER, org, user),
        DropMember(team, user) => bind!(sql::DROP_MEMBER, team, user),
        ClearActive(user, team, org) => bind!(sql::CLEAR_ACTIVE, user, team, org),
        NewTeam(id, org, name, t) => bind!(sql::NEW_TEAM, id, org, name, t, t),
        NewTeamWithDate(id, org, name, t, updated) => bind!(sql::NEW_TEAM, id, org, name, t, updated),
        Add(id, team, user, key, t) => bind!(sql::ADD, id, team, user, key, t),
        Membership(team, user) => bind!(sql::MEMBERSHIP, team, user),
        Teams(org) => bind!(sql::TEAMS, org),
        Team(team, org) => bind!(sql::TEAM, team, org),
    }
}
