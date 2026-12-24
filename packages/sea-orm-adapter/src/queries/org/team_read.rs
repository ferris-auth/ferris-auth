use super::*;
use sea_orm::sea_query::Order;

pub(super) fn list(db: DbBackend, org: &str) -> Statement {
    db.build(
        Query::select()
            .columns([Id, Name, CreatedAt, UpdatedAt, MemberCount])
            .from(Team)
            .and_where(Expr::col(OrganizationId).eq(org))
            .order_by(Id, Order::Asc),
    )
}

pub(super) fn one(db: DbBackend, team: &str, org: &str) -> Statement {
    db.build(
        Query::select()
            .column(Id)
            .from(Team)
            .and_where(Expr::col(Id).eq(team))
            .and_where(Expr::col(OrganizationId).eq(org)),
    )
}
