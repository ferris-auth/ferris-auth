use super::*;
use sea_orm::sea_query::JoinType::InnerJoin;

pub(super) fn target(db: DbBackend, org: &str, id: &str) -> Statement {
    let mut q = Query::select();
    q.columns([
        (Member, UserId),
        (Member, Role),
        (Member, Id),
        (Member, CreatedAt),
        (User, Name),
        (User, Email),
        (User, Image),
    ])
    .from(Member)
    .join(InnerJoin, User, Expr::col((Member, UserId)).equals((User, Id)))
    .and_where(Expr::col((Member, OrganizationId)).eq(org));
    if id.contains('@') {
        q.and_where(Expr::col((User, Email)).eq(id.to_ascii_lowercase()));
    } else {
        q.and_where(Expr::col((Member, Id)).eq(id));
    }
    db.build(&q)
}

pub(super) fn user_teams(db: DbBackend, org: &str, user: &str) -> Statement {
    db.build(
        Query::select()
            .columns([(Team, Id), (Team, Name), (Team, CreatedAt), (Team, UpdatedAt)])
            .from(Team)
            .join(
                InnerJoin,
                TeamMember,
                Expr::col((Team, Id)).equals((TeamMember, TeamId)),
            )
            .and_where(Expr::col((Team, OrganizationId)).eq(org))
            .and_where(Expr::col((TeamMember, UserId)).eq(user))
            .order_by((Team, Id), Order::Asc),
    )
}

pub(super) fn detach(db: DbBackend, team: &str, org: &str, invites: bool) -> Statement {
    let mut update = Query::update();
    if invites {
        update
            .table("invitation")
            .value(TeamId, None::<String>)
            .and_where(Expr::col(TeamId).eq(team))
            .and_where(Expr::col(OrganizationId).eq(org))
            .and_where(Expr::col("status").eq("pending"));
    } else {
        update
            .table(Session)
            .value(ActiveTeamId, None::<String>)
            .and_where(Expr::col(ActiveTeamId).eq(team))
            .and_where(Expr::col(ActiveOrganizationId).eq(org));
    }
    db.build(&update)
}
pub(super) fn remove(db: DbBackend, team: &str, org: Option<&str>) -> Statement {
    if let Some(org) = org {
        return db.build(
            Query::delete()
                .from_table(Team)
                .and_where(Expr::col(Id).eq(team))
                .and_where(Expr::col(OrganizationId).eq(org)),
        );
    }
    db.build(
        Query::delete()
            .from_table(TeamMember)
            .and_where(Expr::col(TeamId).eq(team)),
    )
}
