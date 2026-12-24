use auth_core::storage::passkeys::Op::{self, *};
use sea_orm::{DbBackend, Statement, sea_query::*};
#[derive(Clone, Copy, sea_orm::DeriveIden)]
enum P {
    #[sea_orm(iden = "passkey")]
    Passkey,
    #[sea_orm(iden = "userId")]
    UserId,
    #[sea_orm(iden = "id")]
    Id,
    #[sea_orm(iden = "credentialID")]
    CredentialID,
    #[sea_orm(iden = "counter")]
    Counter,
    #[sea_orm(iden = "publicKey")]
    PublicKey,
    #[sea_orm(iden = "backedUp")]
    BackedUp,
    #[sea_orm(iden = "createdAt")]
    CreatedAt,
}

use P::*;
mod ceremony;
mod register;
pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    let owner = |u: &str| Expr::col(UserId).eq(u);
    match op {
        User(n, t) => {
            use crate::{human_member, user};
            use user::Column as U;
            let members = Query::select()
                .column(human_member::Column::UserId)
                .from(human_member::Entity)
                .to_owned();
            db.build(
                Query::select()
                    .column(U::Id)
                    .from(user::Entity)
                    .and_where(Expr::col(U::Username).eq(n))
                    .and_where(Expr::col(U::Id).in_subquery(members))
                    .and_where(
                        Expr::col(U::Banned)
                            .eq(false)
                            .or(Expr::col(U::BanExpires).lte(t)),
                    ),
            )
        }
        Load(u) => db.build(
            Query::select()
                .column(PublicKey)
                .from(Passkey)
                .and_where(owner(u))
                .limit(10),
        ),
        Add(r) => register::add(db, r, Default::default()),
        Enroll(r, details) => register::add(db, r, details),
        Metadata(u) => db.build(
            Query::select()
                .columns([
                    "id",
                    "name",
                    "credentialID",
                    "counter",
                    "deviceType",
                    "backedUp",
                    "transports",
                    "aaguid",
                    "createdAt",
                ])
                .from(Passkey)
                .and_where(owner(u))
                .order_by(CreatedAt, Order::Asc)
                .order_by(Id, Order::Asc),
        ),
        Rename(u, id, name) => db.build(
            Query::update()
                .table(Passkey)
                .value("name", name)
                .and_where(owner(u))
                .and_where(Expr::col(Id).eq(id)),
        ),
        List(u) => db.build(
            Query::select()
                .columns([Id, CreatedAt])
                .from(Passkey)
                .and_where(owner(u))
                .order_by(CreatedAt, Order::Asc),
        ),
        Revoke(u, id) => db.build(
            Query::delete()
                .from_table(Passkey)
                .and_where(owner(u))
                .and_where(Expr::col(Id).eq(id)),
        ),
        Advance {
            key,
            counter,
            backed,
            user,
            credential,
        } => {
            let mut guard = Expr::col(Counter).lt(counter);
            if counter == 0 {
                guard = guard.or(Expr::col(Counter).eq(0i64));
            }
            db.build(
                Query::update()
                    .table(Passkey)
                    .value(PublicKey, key)
                    .value(Counter, counter)
                    .value(BackedUp, backed)
                    .and_where(owner(user))
                    .and_where(Expr::col(CredentialID).eq(credential))
                    .and_where(guard),
            )
        }
        Prune(t) => ceremony::prune(db, t),
        Start(id, v, e, t) => ceremony::start(db, id, v, e, t),
        Take(h, t) => ceremony::take(db, h, t),
    }
}

#[cfg(test)]
mod tests;
