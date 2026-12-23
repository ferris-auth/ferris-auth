use super::super::session::{Column as S, Entity as Sessions};
use super::*;
use sea_orm::sea_query::Query;

pub use auth_core::storage::NewSession;
pub fn issue(db: DbBackend, managed: bool, s: NewSession<'_>) -> Statement {
    // Keep the guard in INSERT ... SELECT even under an immediate transaction.
    let source = human(managed, s.now, Some(s.organization))
        .select_only()
        .expr(Expr::val(s.id))
        .column(U::Id)
        .expr(Expr::val(s.digest))
        .expr(Expr::val(s.expires))
        .expr(Expr::val(s.agent))
        .expr(Expr::val(s.now))
        .expr(Expr::val(s.now))
        .expr(Expr::val(s.organization))
        .filter(U::Id.eq(s.user))
        .filter(U::TwoFactorEnabled.eq(s.mfa));
    let mut q = Query::insert();
    q.into_table(Sessions)
        .columns([
            S::Id,
            S::UserId,
            S::Token,
            S::ExpiresAt,
            S::UserAgent,
            S::CreatedAt,
            S::UpdatedAt,
            S::ActiveOrganizationId,
        ])
        .select_from(source.into_query())
        .expect("eight fixed session columns");
    db.build(&q)
}

pub fn expire(db: DbBackend, now: i64, prior: Option<&str>) -> Statement {
    Sessions::delete_many()
        .filter(
            Condition::any()
                .add(S::ExpiresAt.lte(now))
                .add_option(prior.map(|t| S::Token.eq(t))),
        )
        .build(db)
}

pub fn logout(db: DbBackend, digest: &str) -> Statement {
    Sessions::delete_many()
        .filter(S::Token.eq(digest))
        .build(db)
}

pub fn revoke_others(db: DbBackend, user: &str, keep: &str) -> Statement {
    Sessions::delete_many()
        .filter(S::UserId.eq(user))
        .filter(S::Id.ne(keep))
        .build(db)
}

pub fn password(
    db: DbBackend,
    user: &str,
    keep: &str,
    old: &str,
    new: &str,
    now: i64,
) -> Statement {
    let valid = eligible_session::Entity::find()
        .select_only()
        .column(E::UserId)
        .filter(E::Id.eq(keep))
        .filter(E::AllowedFrom.lte(now))
        .filter(E::ExpiresAt.gt(now));
    account::Entity::update_many()
        .col_expr(A::Password, Expr::val(new))
        .col_expr(A::UpdatedAt, Expr::val(now))
        .filter(A::ProviderId.eq("credential"))
        .filter(A::UserId.eq(user))
        .filter(A::AccountId.eq(user))
        .filter(A::Password.eq(old))
        .filter(A::UserId.in_subquery(valid.into_query()))
        .build(db)
}
