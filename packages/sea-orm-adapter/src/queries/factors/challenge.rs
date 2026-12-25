use auth_core::storage::factors::Challenge::{self, *};
use sea_orm::{DbBackend, Statement, sea_query::*};

#[derive(Clone, Copy, sea_orm::DeriveIden)]
enum V {
    #[sea_orm(iden = "verification")]
    Verification,
    #[sea_orm(iden = "id")]
    Id,
    #[sea_orm(iden = "identifier")]
    Identifier,
    #[sea_orm(iden = "value")]
    Payload,
    #[sea_orm(iden = "expiresAt")]
    ExpiresAt,
    #[sea_orm(iden = "createdAt")]
    CreatedAt,
    #[sea_orm(iden = "updatedAt")]
    UpdatedAt,
}
use V::*;

pub(super) fn build(db: DbBackend, op: Challenge<'_>) -> Statement {
    match op {
        Prune(k, t) => db.build(
            Query::delete().from_table(Verification).and_where(
                Expr::col(Identifier).eq(k).or(Expr::col(Identifier)
                    .like("2fa-otp-%")
                    .or(Expr::col(Identifier).like("2fa-flow-%"))
                    .and(Expr::col(ExpiresAt).lte(t))),
            ),
        ),
        Clear(prefix) => db.build(
            Query::delete()
                .from_table(Verification)
                .and_where(Expr::col(Identifier).like(prefix)),
        ),
        Put {
            id,
            key,
            value,
            expires,
            now,
        } => db.build(
            Query::insert()
                .into_table(Verification)
                .columns([Id, Identifier, Payload, ExpiresAt, CreatedAt, UpdatedAt])
                .values_panic([
                    id.into(),
                    key.into(),
                    value.into(),
                    expires.into(),
                    now.into(),
                    now.into(),
                ]),
        ),
        Sent(id, k, v, t) => db.build(
            Query::update()
                .table(Verification)
                .value(Payload, v)
                .value(UpdatedAt, t)
                .and_where(Expr::col(Id).eq(id))
                .and_where(Expr::col(Identifier).eq(k))
                .and_where(Expr::col(ExpiresAt).gt(t))
                .and_where(Expr::col(Payload).eq("pending")),
        ),
        Find(id) => db.build(
            Query::select()
                .columns([Identifier, Payload, ExpiresAt])
                .from(Verification)
                .and_where(Expr::col(Id).eq(id))
                .and_where(Expr::col(Identifier).like("2fa-flow-%")),
        ),
        Take(k) => db.build(
            Query::delete()
                .from_table(Verification)
                .and_where(Expr::col(Identifier).eq(k))
                .and_where(Expr::col(Payload).ne("pending"))
                .returning(Query::returning().columns([Id, Payload, ExpiresAt])),
        ),
    }
}
