use super::*;
use sea_orm::sea_query::SelectStatement;

pub(super) fn check(db: DbBackend, digest: &str, c: &str, org: &str) -> Statement {
    let mut q = authorized(db, digest, c, org);
    q.columns([
        (Apikey, Id),
        (Apikey, ReferenceId),
        (Apikey, Enabled),
        (Apikey, ExpiresAt),
        (Apikey, Permissions),
        (Apikey, RequestCount),
        (KeyScope, WindowStart),
        (Apikey, Remaining),
        (Apikey, RefillInterval),
        (Apikey, RefillAmount),
        (Apikey, LastRefillAt),
        (Apikey, CreatedAt),
    ]);
    db.build(&q)
}

pub(super) fn purge(
    db: DbBackend, id: &str, digest: &str, config: &str, org: &str, now: i64,
) -> Statement {
    db.build(Query::delete().from_table(Apikey)
        .and_where(Expr::col(Id).eq(id))
        .and_where(Expr::col(Enabled).eq(true))
        .and_where(Expr::col(ExpiresAt).lte(now))
        .and_where(Expr::col(Id).in_subquery(
            authorized(db, digest, config, org).column((Apikey, Id)).to_owned(),
        )))
}

fn authorized(db: DbBackend, digest: &str, c: &str, org: &str) -> SelectStatement {
    super::eligibility::eligible(db)
        .and_where(Expr::col(Key).eq(digest))
        .and_where(Expr::col(ConfigId).eq(c))
        .and_where(Expr::col((KeyScope, OrganizationId)).eq(org))
        .to_owned()
}

pub(super) fn debit(
    db: DbBackend,
    next: i64,
    t: i64,
    id: &str,
    prior: i64,
    remaining: Option<i64>,
) -> Statement {
    let guard = match remaining {
        Some(x) => Expr::col(Remaining).eq(x),
        None => Expr::col(Remaining).is_null(),
    };
    db.build(
        Query::update()
            .table(Apikey)
            .value(Remaining, Expr::col(Remaining).sub(1i64))
            .value(RequestCount, next)
            .value(LastRequest, t)
            .value(UpdatedAt, t)
            .and_where(Expr::col(Id).eq(id))
            .and_where(Expr::col(RequestCount).eq(prior))
            .and_where(guard)
            .and_where(Expr::col(Enabled).eq(true))
            .and_where(Expr::col(ExpiresAt).gt(t))
            .cond_where(
                Cond::any()
                    .add(Expr::col(Remaining).is_null())
                    .add(Expr::col(Remaining).gt(0i64)),
            ),
    )
}
