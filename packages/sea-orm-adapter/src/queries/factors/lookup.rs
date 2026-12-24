use super::*;
use crate::eligible_session::{Column as E, Entity};

pub(super) fn load(db: DbBackend, user: &str, now: i64, session: Option<&str>) -> Statement {
    let mut q = Query::select();
    q.columns([Secret, BackupCodes, LastStep])
        .from(TwoFactor)
        .inner_join(
            FactorState,
            Expr::col((TwoFactor, UserId)).equals((FactorState, UserId)),
        )
        .and_where(Expr::col((TwoFactor, UserId)).eq(user))
        .and_where(
            Expr::col(LockedUntil)
                .is_null()
                .or(Expr::col(LockedUntil).lte(now)),
        )
        .and_where(Expr::col(Verified).eq(session.is_none()));
    if let Some(id) = session {
        let active = Query::select()
            .column(E::Id)
            .from(Entity)
            .and_where(Expr::col(E::AllowedFrom).lte(now))
            .and_where(Expr::col(E::Id).eq(id))
            .and_where(Expr::col(E::UserId).eq(user))
            .and_where(Expr::col(E::ExpiresAt).gt(now))
            .to_owned();
        q.and_where(Expr::col(PendingSession).eq(id))
            .and_where(Expr::col(PendingUntil).gt(now))
            .and_where(Expr::exists(active));
    }
    db.build(&q)
}
