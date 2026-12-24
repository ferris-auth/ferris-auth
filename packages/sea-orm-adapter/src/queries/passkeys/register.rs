use super::*;
use crate::eligible_session::{Column as E, Entity};
use auth_core::storage::passkeys::{Details, Registration};

pub(super) fn add(db: DbBackend, r: Registration<'_>, details: Details<'_>) -> Statement {
    let active = Query::select()
        .column(E::Id)
        .from(Entity)
        .and_where(Expr::col(E::AllowedFrom).lte(r.now))
        .and_where(Expr::col(E::UserId).eq(r.user))
        .and_where(Expr::col(E::Id).eq(r.session))
        .and_where(Expr::col(E::ExpiresAt).gt(r.now))
        .to_owned();
    let count = Query::select()
        .expr(Expr::col(Id).count())
        .from(Passkey)
        .and_where(Expr::col(UserId).eq(r.user))
        .to_owned();
    let row = Query::select()
        .exprs([
            Expr::val(r.id),
            Expr::val(r.user),
            Expr::val(r.key),
            Expr::val(r.credential),
            Expr::val(r.counter),
            Expr::val(r.device),
            Expr::val(r.backed),
            Expr::val(r.now),
            Expr::val(details.name),
            Expr::val(details.transports),
            Expr::val(details.aaguid),
        ])
        .and_where(Expr::exists(active))
        .and_where(Expr::from(count).lt(10i64))
        .to_owned();
    db.build(
        Query::insert()
            .into_table(Passkey)
            .columns([
                "id",
                "userId",
                "publicKey",
                "credentialID",
                "counter",
                "deviceType",
                "backedUp",
                "createdAt",
                "name",
                "transports",
                "aaguid",
            ])
            .select_from(row)
            .expect("fixed registration columns"),
    )
}
