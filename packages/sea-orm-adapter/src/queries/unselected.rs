use super::*;
use crate::session;
use sea_orm::sea_query::{Expr, Query};
use session::Column as S;

pub(super) fn lookup(
    db: DbBackend,
    digest: &str,
    now: i64,
    teams: bool,
    factors: bool,
) -> Statement {
    let relation = user::Entity::belongs_to(session::Entity)
        .from(U::Id)
        .to(S::UserId);
    let mut selected = human(false, now, None)
        .join(JoinType::InnerJoin, relation.into())
        .column_as(S::Id, "sessionId")
        .column(S::ExpiresAt)
        .column_as(S::CreatedAt, "sessionCreated")
        .column_as(S::UpdatedAt, "sessionUpdated")
        .filter(S::Token.eq(digest))
        .filter(S::ExpiresAt.gt(now))
        .filter(S::ActiveOrganizationId.is_null())
        .filter(Expr::col((session::Entity, "impersonatedBy")).is_null());
    QueryTrait::query(&mut selected)
        .expr(Expr::col((session::Entity, "ipAddress")))
        .expr(Expr::col((session::Entity, S::UserAgent)));
    if teams {
        selected = selected.filter(Expr::col((session::Entity, "activeTeamId")).is_null());
    }
    let mut proof = Condition::any().add(U::TwoFactorEnabled.eq(false));
    if factors {
        let matching = Query::select()
            .column(("factor_session", "sessionId"))
            .from("factor_session")
            .and_where(Expr::col(("factor_session", "sessionId")).equals((session::Entity, S::Id)))
            .and_where(Expr::col(("factor_session", "userId")).equals((session::Entity, S::UserId)))
            .to_owned();
        proof = proof.add(Expr::exists(matching));
    }
    selected.filter(proof).build(db)
}

pub(super) fn change(
    db: DbBackend,
    session: &str,
    user: &str,
    target: Option<&str>,
    at: i64,
) -> Statement {
    db.build(
        Query::update()
            .table("session")
            .value("activeOrganizationId", target)
            .value("activeTeamId", Option::<String>::None)
            .value("updatedAt", at)
            .and_where(Expr::col("id").eq(session))
            .and_where(Expr::col("userId").eq(user))
            .and_where(Expr::col("expiresAt").gt(at))
            .and_where(Expr::col("impersonatedBy").is_null()),
    )
}
