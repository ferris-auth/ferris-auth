use super::*;

pub(super) fn switch(
    db: DbBackend,
    session: &str,
    user: &str,
    from: &str,
    to: &str,
    teams: bool,
    at: i64,
) -> Statement {
    let mut query = Query::update();
    query
        .table(Session)
        .value(ActiveOrganizationId, to)
        .value(UpdatedAt, at)
        .and_where(Expr::col(Id).eq(session))
        .and_where(Expr::col(UserId).eq(user))
        .and_where(Expr::col(ActiveOrganizationId).eq(from));
    if teams && from != to {
        query.value(ActiveTeamId, None::<String>);
    }
    db.build(&query)
}

pub(super) fn clear_sessions(db: DbBackend, user: &str, org: &str) -> Statement {
    db.build(
        Query::delete()
            .from_table(Session)
            .and_where(Expr::col(UserId).eq(user))
            .and_where(Expr::col(ActiveOrganizationId).eq(org)),
    )
}
