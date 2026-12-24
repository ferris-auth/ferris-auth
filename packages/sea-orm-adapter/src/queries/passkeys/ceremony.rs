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
const KIND: &str = "auth-passkey";
pub(super) fn prune(db: DbBackend, t: i64) -> Statement {
    db.build(
        Query::delete()
            .from_table(Verification)
            .and_where(Expr::col(Identifier).eq(KIND))
            .and_where(Expr::col(ExpiresAt).lte(t)),
    )
}
pub(super) fn start(db: DbBackend, id: &str, v: &str, e: i64, t: i64) -> Statement {
    db.build(
        Query::insert()
            .into_table(Verification)
            .columns([Id, Identifier, Payload, ExpiresAt, CreatedAt, UpdatedAt])
            .values_panic([
                id.into(),
                KIND.into(),
                v.into(),
                e.into(),
                t.into(),
                t.into(),
            ]),
    )
}
pub(super) fn take(db: DbBackend, h: &str, t: i64) -> Statement {
    let handle = match db {
        DbBackend::Postgres => Func::cust("json_extract_path_text")
            .arg(Expr::col(Payload).cast_as("json"))
            .arg("handle"),
        _ => Func::cust("json_extract")
            .arg(Expr::col(Payload))
            .arg("$.handle"),
    };
    db.build(
        Query::delete()
            .from_table(Verification)
            .and_where(Expr::col(Identifier).eq(KIND))
            .and_where(Expr::from(handle).eq(h))
            .and_where(Expr::col(ExpiresAt).gt(t))
            .returning(Query::returning().column(Payload)),
    )
}
