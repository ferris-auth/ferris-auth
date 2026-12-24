use auth_core::storage::factors::Op::{self, *};
use sea_orm::{DbBackend, Statement, sea_query::*};
#[derive(Clone, Copy, sea_orm::DeriveIden)]
enum F {
    #[sea_orm(iden = "twoFactor")]
    TwoFactor,
    #[sea_orm(iden = "factor_state")]
    FactorState,
    #[sea_orm(iden = "factor_session")]
    FactorSession,
    #[sea_orm(iden = "userId")]
    UserId,
    #[sea_orm(iden = "id")]
    Id,
    #[sea_orm(iden = "sessionId")]
    SessionId,
    #[sea_orm(iden = "secret")]
    Secret,
    #[sea_orm(iden = "backupCodes")]
    BackupCodes,
    #[sea_orm(iden = "verified")]
    Verified,
    #[sea_orm(iden = "failedVerificationCount")]
    FailedVerificationCount,
    #[sea_orm(iden = "lockedUntil")]
    LockedUntil,
    #[sea_orm(iden = "lastStep")]
    LastStep,
    #[sea_orm(iden = "pendingSession")]
    PendingSession,
    #[sea_orm(iden = "pendingUntil")]
    PendingUntil,
}

use F::*;
mod lookup;
pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    let owner = |u: &str| Expr::col(UserId).eq(u);
    match op {
        Enroll {
            id,
            user,
            secret,
            codes,
        } => db.build(
            Query::insert()
                .into_table(TwoFactor)
                .columns([Id, UserId, Secret, BackupCodes])
                .values_panic([id.into(), user.into(), secret.to_vec().into(), codes.into()])
                .on_conflict(
                    OnConflict::column(UserId)
                        .update_columns([Secret, BackupCodes])
                        .action_and_where(Expr::col((TwoFactor, Verified)).eq(false))
                        .to_owned(),
                ),
        ),
        Pending(u, s, t) => db.build(
            Query::insert()
                .into_table(FactorState)
                .columns([UserId, PendingSession, PendingUntil])
                .values_panic([u.into(), s.into(), t.into()])
                .on_conflict(
                    OnConflict::column(UserId)
                        .update_columns([PendingSession, PendingUntil])
                        .to_owned(),
                ),
        ),
        Load(u, t, s) => lookup::load(db, u, t, s),
        Failure(t, u) => {
            let failures = Expr::col(FailedVerificationCount);
            let until = Expr::case(failures.clone().gte(4i64), t).finally(None::<i64>);
            db.build(
                Query::update()
                    .table(TwoFactor)
                    .value(FailedVerificationCount, failures.add(1i64).modulo(5i64))
                    .value(LockedUntil, until)
                    .and_where(owner(u)),
            )
        }
        Advance(step, u) => db.build(
            Query::update()
                .table(FactorState)
                .value(LastStep, step)
                .value(PendingSession, None::<String>)
                .value(PendingUntil, None::<i64>)
                .and_where(owner(u)),
        ),
        Verify(c, u) => db.build(
            Query::update()
                .table(TwoFactor)
                .value(BackupCodes, c)
                .value(FailedVerificationCount, 0i64)
                .value(LockedUntil, None::<i64>)
                .value(Verified, true)
                .and_where(owner(u)),
        ),
        Session(s, u) => db.build(
            Query::insert()
                .into_table(FactorSession)
                .columns([SessionId, UserId])
                .values_panic([s.into(), u.into()]),
        ),
        Enable(t, u) => {
            use crate::user::{Column as U, Entity};
            db.build(
                Query::update()
                    .table(Entity)
                    .value(U::TwoFactorEnabled, true)
                    .value(U::UpdatedAt, t)
                    .and_where(Expr::col(U::Id).eq(u)),
            )
        }
    }
}

#[cfg(test)]
mod tests;
