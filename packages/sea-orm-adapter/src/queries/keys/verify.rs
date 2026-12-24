use super::*;
use sea_orm::sea_query::Func;

fn authority() -> Cond {
    Cond::any()
        .add(
            Cond::all()
                .add(Expr::col(ConfigId).eq("user"))
                .add(Expr::col(ReferenceId).equals((User, Id))),
        )
        .add(
            Cond::all()
                .add(Expr::col(ConfigId).eq("organization"))
                .add(Expr::col(ReferenceId).equals((Organization, Id)))
                .add(Expr::col((Member, Role)).eq("owner")),
        )
}
pub(super) fn check(db: DbBackend, digest: &str, c: &str, org: &str) -> Statement {
    let mut q = Query::select();
    q.columns([
        (Apikey, Id),
        (Apikey, ReferenceId),
        (Apikey, Enabled),
        (Apikey, ExpiresAt),
        (Apikey, Permissions),
        (Apikey, RequestCount),
        (KeyScope, WindowStart),
        (Apikey, Remaining),
    ])
    .from(Apikey)
    .join(InnerJoin, KeyScope, Expr::col(KeyId).equals((Apikey, Id)))
    .join(
        InnerJoin,
        User,
        Expr::col((User, Id)).equals((KeyScope, IssuerId)),
    )
    .join(
        InnerJoin,
        Member,
        Cond::all()
            .add(Expr::col((Member, UserId)).equals((User, Id)))
            .add(Expr::col((Member, OrganizationId)).equals((KeyScope, OrganizationId))),
    )
    .join(
        InnerJoin,
        Organization,
        Expr::col((Organization, Id)).equals((Member, OrganizationId)),
    )
    .and_where(Expr::col(Key).eq(digest))
    .and_where(Expr::col(ConfigId).eq(c))
    .and_where(Expr::col((KeyScope, OrganizationId)).eq(org))
    .and_where(Expr::col((User, Banned)).eq(false))
    .and_where(Expr::col((User, Role)).is_in(["user", "admin", "superadmin"]))
    .and_where(Expr::col(RefillInterval).is_null())
    .and_where(Expr::col(RefillAmount).is_null())
    .and_where(Expr::col(LastRefillAt).is_null());
    // Only SQLite permits mixed storage classes in an integer column.
    if db == DbBackend::Sqlite {
        let kind = Func::cust("typeof").arg(Expr::col(Remaining));
        q.cond_where(
            Cond::any()
                .add(Expr::col(Remaining).is_null())
                .add(Expr::from(kind).eq("integer")),
        );
    }
    q.and_where(Expr::col(RateLimitEnabled).eq(true))
        .and_where(Expr::col(RateLimitMax).eq(10i64))
        .and_where(Expr::col(RateLimitTimeWindow).eq(86400000i64))
        .cond_where(authority());
    db.build(&q)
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
