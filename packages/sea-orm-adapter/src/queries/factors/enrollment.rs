use super::*;

// Native SQLite indexes userId without a UNIQUE constraint. Select the
// existing row in the same write and conflict only on its primary key.
pub(super) fn sqlite(id: &str, user: &str, secret: &[u8], codes: &str) -> Statement {
    let current = Query::select()
        .column(Id)
        .from(TwoFactor)
        .and_where(Expr::col(UserId).eq(user))
        .to_owned();
    let pk = Func::coalesce([Expr::from(current), Expr::val(id)]);
    DbBackend::Sqlite.build(
        Query::insert()
            .into_table(TwoFactor)
            .columns([
                Id,
                UserId,
                Secret,
                BackupCodes,
                Verified,
                FailedVerificationCount,
            ])
            .values_panic([
                pk.into(),
                user.into(),
                secret.to_vec().into(),
                codes.into(),
                false.into(),
                0i64.into(),
            ])
            .on_conflict(
                OnConflict::column(Id)
                    .update_columns([Secret, BackupCodes])
                    .action_and_where(Expr::col((TwoFactor, UserId)).eq(user))
                    .action_and_where(Expr::col((TwoFactor, Verified)).eq(false))
                    .to_owned(),
            ),
    )
}

pub(super) fn standard(
    db: DbBackend,
    id: &str,
    user: &str,
    secret: &[u8],
    codes: &str,
) -> Statement {
    db.build(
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
    )
}

pub(super) fn pending(db: DbBackend, u: &str, s: &str, t: i64) -> Statement {
    db.build(
        Query::insert()
            .into_table(FactorState)
            .columns([UserId, PendingSession, PendingUntil])
            .values_panic([u.into(), s.into(), t.into()])
            .on_conflict(
                OnConflict::column(UserId)
                    .update_columns([PendingSession, PendingUntil])
                    .to_owned(),
            ),
    )
}
