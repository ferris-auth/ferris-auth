use super::*;
use sea_orm::sea_query::{Cond, JoinType::InnerJoin};

pub(in crate::queries) fn actor(db: DbBackend, id: &str, t: i64) -> Statement {
    db.build(
        Query::select()
            .columns([
                (EligibleSession, UserId),
                (EligibleSession, ActiveOrganizationId),
            ])
            .from(EligibleSession)
            .join(
                InnerJoin,
                User,
                Expr::col((User, Id)).equals((EligibleSession, UserId)),
            )
            .and_where(Expr::col((EligibleSession, Id)).eq(id))
            .and_where(Expr::col((EligibleSession, ExpiresAt)).gt(t))
            .and_where(Expr::col((EligibleSession, AllowedFrom)).lte(t))
            .and_where(Expr::col((User, Role)).is_in(["user", "admin", "superadmin"])),
    )
}
pub(in crate::queries) fn role(db: DbBackend, user: &str, org: &str) -> Statement {
    db.build(
        Query::select()
            .column(Role)
            .from(Member)
            .and_where(Expr::col(UserId).eq(user))
            .and_where(Expr::col(OrganizationId).eq(org)),
    )
}
pub(super) fn owner(db: DbBackend, user: &str) -> Statement {
    db.build(
        Query::select()
            .column(Id)
            .from(User)
            .and_where(Expr::col(Id).eq(user))
            .and_where(Expr::col(Role).is_in(["user", "admin", "superadmin"]))
            .cond_where(
                Cond::any()
                    .add(Expr::col(Banned).is_null())
                    .add(Expr::col(Banned).eq(false)),
            ),
    )
}
pub(super) fn members(db: DbBackend, org: &str, one: bool, user: &str) -> Statement {
    db.build(
        Query::select()
            .columns([
                (Member, Id),
                (Member, UserId),
                (Member, Role),
                (Member, CreatedAt),
                (User, Name),
                (User, Email),
                (User, Image),
            ])
            .from(Member)
            .join(
                InnerJoin,
                User,
                Expr::col((Member, UserId)).equals((User, Id)),
            )
            .and_where(Expr::col((Member, OrganizationId)).eq(org))
            .cond_where(
                Cond::any()
                    .add(Expr::val(one as i64).eq(0i64))
                    .add(Expr::col((Member, UserId)).eq(user)),
            )
            .order_by((Member, Id), Order::Asc),
    )
}
pub(super) fn team_members(db: DbBackend, team: &str, org: &str) -> Statement {
    db.build(
        Query::select()
            .columns([
                (TeamMember, Id),
                (TeamMember, UserId),
                (TeamMember, CreatedAt),
            ])
            .from(TeamMember)
            .join(
                InnerJoin,
                Team,
                Expr::col((TeamMember, TeamId)).equals((Team, Id)),
            )
            .join(
                InnerJoin,
                Member,
                Cond::all()
                    .add(Expr::col((Member, UserId)).equals((TeamMember, UserId)))
                    .add(Expr::col((Member, OrganizationId)).equals((Team, OrganizationId))),
            )
            .and_where(Expr::col((TeamMember, TeamId)).eq(team))
            .and_where(Expr::col((Team, OrganizationId)).eq(org)),
    )
}
pub(super) fn organizations(db: DbBackend, user: &str) -> Statement {
    db.build(
        Query::select()
            .columns([Id, Name, Slug, CreatedAt, Logo, Metadata].map(|c| (Organization, c)))
            .from(Organization)
            .join(
                InnerJoin,
                Member,
                Expr::col((Member, OrganizationId)).equals((Organization, Id)),
            )
            .and_where(Expr::col((Member, UserId)).eq(user))
            .order_by((Organization, Id), Order::Asc),
    )
}
