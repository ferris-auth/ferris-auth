use super::*;

pub(super) fn clear(db: DbBackend, id: &str, now: i64) -> Statement {
    db.build(
        Query::update()
            .table("user")
            .value("banned", false)
            .value("banReason", None::<String>)
            .value("banExpires", None::<i64>)
            .value("updatedAt", now)
            .and_where(Expr::col("id").eq(id))
            .and_where(Expr::col("banned").eq(true))
            .and_where(Expr::col("banExpires").lte(now)),
    )
}
