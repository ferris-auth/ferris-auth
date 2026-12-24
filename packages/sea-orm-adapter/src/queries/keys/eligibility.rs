use super::*;
use sea_orm::sea_query::{Func, SelectStatement};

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
pub(super) fn eligible(db: DbBackend) -> SelectStatement {
    let mut q = Query::select();
    q.from(Apikey)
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
        .and_where(Expr::col((User, Banned)).eq(false))
        .and_where(Expr::col((User, Role)).is_in(["user", "admin", "superadmin"]));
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
    q
}
