use super::*;
use auth_core::storage::keys::{KeyList, KeyPage, KeySort};
use sea_orm::sea_query::{Func, NullOrdering, Order, SelectStatement};

fn scope_query(s: KeyList<'_>) -> SelectStatement {
    Query::select()
        .from(Apikey)
        .join(InnerJoin, KeyScope, Expr::col(KeyId).equals((Apikey, Id)))
        .and_where(Expr::col(ConfigId).eq(s.config))
        .and_where(Expr::col(ReferenceId).eq(s.reference))
        .and_where(Expr::col(OrganizationId).eq(s.organization))
        .cond_where(scope(s.user))
        .to_owned()
}

pub(super) fn count(db: DbBackend, scope: KeyList<'_>) -> Statement {
    db.build(scope_query(scope).expr(Func::count(Expr::col((Apikey, Id)))))
}

pub(super) fn page(db: DbBackend, s: KeyList<'_>, p: KeyPage) -> Statement {
    let field = match p.sort {
        KeySort::Id => Id,
        KeySort::Name => Name,
        KeySort::CreatedAt => CreatedAt,
        KeySort::ExpiresAt => ExpiresAt,
        KeySort::UpdatedAt => UpdatedAt,
        KeySort::RequestCount => RequestCount,
        KeySort::LastRequest => LastRequest,
        KeySort::Remaining => Remaining,
    };
    let (order, nulls) = if p.descending {
        (Order::Desc, NullOrdering::Last)
    } else {
        (Order::Asc, NullOrdering::First)
    };
    db.build(
        scope_query(s)
            .column((Apikey, Id))
            .order_by_with_nulls((Apikey, field), order, nulls)
            .order_by((Apikey, Id), Order::Asc)
            .limit(p.limit.unwrap_or(i64::MAX) as u64)
            .offset(p.offset.unwrap_or(0) as u64),
    )
}
