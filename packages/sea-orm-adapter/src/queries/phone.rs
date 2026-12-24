use auth_core::storage::phone::Op::{self, *};
use sea_orm::{DbBackend, Statement, sea_query::*};
#[derive(Clone, Copy, sea_orm::DeriveIden)]
enum P {
    #[sea_orm(iden = "phone_otp")]
    PhoneOtp,
    #[sea_orm(iden = "phone_rate")]
    PhoneRate,
    #[sea_orm(iden = "bucket")]
    Bucket,
    #[sea_orm(iden = "at")]
    At,
    #[sea_orm(iden = "userId")]
    UserId,
    #[sea_orm(iden = "id")]
    Id,
    #[sea_orm(iden = "digest")]
    Digest,
    #[sea_orm(iden = "expires")]
    Expires,
    #[sea_orm(iden = "attempts")]
    Attempts,
    #[sea_orm(iden = "sent")]
    Sent,
}

use P::*;
mod lookup;
pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    let by_id = |id: &str| Expr::col(Id).eq(id);
    match op {
        Eligible(n) => lookup::eligible(db, n),
        Now => lookup::now(db),
        Charge {
            bucket,
            at,
            since,
            cap,
        } => {
            let count = Query::select()
                .expr(Expr::col(At).count())
                .from(PhoneRate)
                .and_where(Expr::col(Bucket).eq(bucket.to_vec()))
                .and_where(Expr::col(At).gt(since))
                .to_owned();
            let row = Query::select()
                .expr(Expr::val(bucket.to_vec()))
                .expr(Expr::val(at))
                .and_where(Expr::from(count).lt(cap))
                .to_owned();
            db.build(
                Query::insert()
                    .into_table(PhoneRate)
                    .columns([Bucket, At])
                    .select_from(row)
                    .expect("fixed rate columns"),
            )
        }
        PruneRate(t) => db.build(
            Query::delete()
                .from_table(PhoneRate)
                .and_where(Expr::col(At).lte(t)),
        ),
        PruneOtp(t) => db.build(
            Query::delete()
                .from_table(PhoneOtp)
                .and_where(Expr::col(Expires).lte(t)),
        ),
        Store {
            user,
            id,
            digest,
            expires,
        } => {
            let mut q = Query::insert();
            q.into_table(PhoneOtp)
                .columns([UserId, Id, Digest, Expires])
                .values_panic([
                    user.into(),
                    id.into(),
                    digest.to_vec().into(),
                    expires.into(),
                ]);
            if db == DbBackend::Postgres {
                q.on_conflict(
                    OnConflict::column(UserId)
                        .update_columns([Id, Digest, Expires])
                        .value(P::Sent, false)
                        .value(Attempts, 0i64)
                        .to_owned(),
                );
            } else {
                q.replace();
            }
            db.build(&q)
        }
        Delete(id) => db.build(Query::delete().from_table(PhoneOtp).and_where(by_id(id))),
        Op::Sent(id, t) => db.build(
            Query::update()
                .table(PhoneOtp)
                .value(P::Sent, true)
                .and_where(by_id(id))
                .and_where(Expr::col(Expires).gt(t)),
        ),
        Load(u) => db.build(
            Query::select()
                .columns([Id, Digest, Expires, Attempts])
                .from(PhoneOtp)
                .and_where(Expr::col(UserId).eq(u))
                .and_where(Expr::col(P::Sent).eq(true)),
        ),
        Attempt(id) => db.build(
            Query::update()
                .table(PhoneOtp)
                .value(Attempts, Expr::col(Attempts).add(1i64))
                .and_where(by_id(id)),
        ),
    }
}

#[cfg(test)]
mod tests;
