use auth_core::storage::org::Op;
use sea_orm::{
    DbBackend, Statement,
    sea_query::{Expr, ExprTrait, Order, Query},
};
pub(super) mod columns;
use columns::Col::*;
mod manage;
mod select;
mod lifecycle;
mod invites;
mod invitations;
pub(super) mod read;
mod writes;

pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    match op {
        Op::Invite(t) => invites::build(db,t),
        Op::Lifecycle(task) => lifecycle::build(db, task),
        Op::Invitations(o, teams) => invitations::list(db, o, teams),
        Op::SetRole(i, o, r) => writes::role(db, i, o, r),
        Op::Actor(id, t) => read::actor(db, id, t),
        Op::Role(user, org) => read::role(db, user, org),
        Op::Members(org, one, user) => read::members(db, org, one, user),
        Op::TeamMembers(team, org) => read::team_members(db, team, org),
        Op::Organizations(user) => read::organizations(db, user),
        Op::Target(org, id) => manage::target(db, org, id),
        Op::UserTeams(org, user) => manage::user_teams(db, org, user),
        Op::DetachInvites(t, o) => manage::detach(db, t, o, true),
        Op::DetachSessions(t, o) => manage::detach(db, t, o, false),
        Op::DropSeats(t) => manage::remove(db, t, None),
        Op::DropTeam(t, o) => manage::remove(db, t, Some(o)),
        Op::ClearTeams(user, org) => writes::clear(db, user, org),
        Op::ClearSessions(u,o) => select::clear_sessions(db,u,o),
        Op::SwitchOrg{session,user,from,to,teams,at} => select::switch(db,session,user,from,to,teams,at),
        Op::Remove(id, org) => db.build(
            Query::delete()
                .from_table(Member)
                .and_where(Expr::col(Id).eq(id))
                .and_where(Expr::col(OrganizationId).eq(org)),
        ),
        Op::Owner(user) => read::owner(db, user),
        Op::Slug(slug) => db.build(
            Query::select()
                .column(Id)
                .from(Organization)
                .and_where(Expr::col(Slug).eq(slug)),
        ),
        Op::Create(id, name, slug, t) => writes::create(db, id, name, slug, t),
        Op::AddOwner(id, org, user, t) => writes::owner(db, id, org, user, t),
        Op::Rename(name, t, team, org) => writes::rename(db, name, t, team, org),
        Op::Created(team) => db.build(
            Query::select()
                .column(CreatedAt)
                .from(Team)
                .and_where(Expr::col(Id).eq(team)),
        ),
        Op::Member(org, user) => db.build(
            Query::select()
                .column(Id)
                .from(Member)
                .and_where(Expr::col(OrganizationId).eq(org))
                .and_where(Expr::col(UserId).eq(user)),
        ),
        Op::DropMember(team, user) => db.build(
            Query::delete()
                .from_table(TeamMember)
                .and_where(Expr::col(TeamId).eq(team))
                .and_where(Expr::col(UserId).eq(user)),
        ),
        Op::ClearActive(user, team, org) => writes::clear_active(db, user, team, org),
        Op::NewTeam(id, org, name, t) => writes::new_team(db, id, org, name, t),
        Op::Add(id, team, user, key, t) => writes::add(db, id, team, user, key, t),
        Op::Membership(team, user) => db.build(
            Query::select()
                .columns([Id, CreatedAt])
                .from(TeamMember)
                .and_where(Expr::col(TeamId).eq(team))
                .and_where(Expr::col(UserId).eq(user)),
        ),
        Op::Teams(org) => db.build(
            Query::select()
                .columns([Id, Name, CreatedAt, UpdatedAt, MemberCount])
                .from(Team)
                .and_where(Expr::col(OrganizationId).eq(org))
                .order_by(Id, Order::Asc),
        ),
        Op::Team(team, org) => db.build(
            Query::select()
                .column(Id)
                .from(Team)
                .and_where(Expr::col(Id).eq(team))
                .and_where(Expr::col(OrganizationId).eq(org)),
        ),
    }
}
