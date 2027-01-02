use super::*;
pub(super) fn build(db: DbBackend, op: Op<'_>) -> Statement {
    match op {
        Op::OwnedSession(user, key, by_id) => db.build(
            Query::select()
                .column("id")
                .from("session")
                .and_where(Expr::col("userId").eq(user))
                .and_where(Expr::col(if by_id { "id" } else { "token" }).eq(key)),
        ),
        Op::RevokeOwned(user, key, by_id) => db.build(
            Query::delete()
                .from_table("session")
                .and_where(Expr::col("userId").eq(user))
                .and_where(Expr::col(if by_id { "id" } else { "token" }).eq(key)),
        ),
        Op::RevokeActiveOthers(user, keep, now) => db.build(
            Query::delete()
                .from_table("session")
                .and_where(Expr::col("userId").eq(user))
                .and_where(Expr::col("id").ne(keep))
                .and_where(Expr::col("expiresAt").gt(now)),
        ),
        Op::Sessions(id, teams) => {
            let mut sessions = Query::select();
            sessions.columns(auth_core::storage::admin::SESSION_FIELDS);
            if teams {
                sessions.column("activeTeamId");
            }
            return db.build(
                sessions
                    .from("session")
                    .and_where(Expr::col("userId").eq(id))
                    .order_by("id", Order::Asc),
            );
        }
        Op::RevokeUser(id) | Op::RevokeId(id) => {
            let key = if matches!(op, Op::RevokeUser(_)) {
                "userId"
            } else {
                "id"
            };
            return db.build(
                Query::delete()
                    .from_table("session")
                    .and_where(Expr::col(key).eq(id)),
            );
        }
        _ => unreachable!("only session operations"),
    }
}
