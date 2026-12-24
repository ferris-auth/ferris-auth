use super::*;

pub(super) fn build(db: DbBackend, op: Op<'_>) -> Statement {
    match op {
        Op::Inspect(id) => db.build(
            Query::select()
                .columns([Metadata, RefillAmount, RefillInterval, LastRefillAt])
                .from(Apikey)
                .and_where(Expr::col(Id).eq(id)),
        ),
        Op::Configure {
            id,
            metadata,
            amount,
            interval,
            remaining,
        } => db.build(
            Query::update()
                .table(Apikey)
                .value(Metadata, metadata)
                .value(RefillAmount, amount)
                .value(RefillInterval, interval)
                .value(Remaining, remaining)
                .and_where(Expr::col(Id).eq(id))
                .and_where(Expr::col(RequestCount).eq(0i64)),
        ),
        Op::Refill {
            id,
            amount,
            interval,
            last,
            remaining,
            now,
        } => db.build(
            Query::update()
                .table(Apikey)
                .value(Remaining, amount)
                .value(LastRefillAt, now)
                .and_where(Expr::col(Id).eq(id))
                .and_where(Expr::col(RefillAmount).eq(amount))
                .and_where(Expr::col(RefillInterval).eq(interval))
                .and_where(match last {
                    Some(t) => Expr::col(LastRefillAt).eq(t),
                    None => Expr::col(LastRefillAt).is_null(),
                })
                .and_where(Expr::col(Remaining).eq(remaining))
                .and_where(Expr::col(Enabled).eq(true))
                .and_where(Expr::col(ExpiresAt).gt(now)),
        ),
        _ => unreachable!(),
    }
}
