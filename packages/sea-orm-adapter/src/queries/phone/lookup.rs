use crate::user::{Column as U, Entity};
use sea_orm::{DbBackend, Statement, sea_query::*};
#[derive(Clone, Copy, sea_orm::DeriveIden)]
enum C {
    #[sea_orm(iden = "member")]
    Member,
    #[sea_orm(iden = "role")]
    Role,
    #[sea_orm(iden = "userId")]
    UserId,
    #[sea_orm(iden = "phoneNumber")]
    PhoneNumber,
    #[sea_orm(iden = "phoneNumberVerified")]
    PhoneNumberVerified,
}

pub(super) fn eligible(db: DbBackend, n: &str) -> Statement {
    let elevated = Query::select()
        .column(C::UserId)
        .from(C::Member)
        .and_where(Expr::col(C::UserId).equals((Entity, U::Id)))
        .and_where(
            Expr::col(C::Role)
                .ne("member")
                .or(Expr::col(C::Role).is_null()),
        )
        .to_owned();
    db.build(
        Query::select()
            .column(U::Id)
            .from(Entity)
            .and_where(Expr::col(C::PhoneNumber).eq(n))
            .and_where(Expr::col(C::PhoneNumberVerified).eq(true))
            .and_where(Expr::col(U::Role).eq("user"))
            .and_where(Expr::col(U::Banned).eq(false))
            .and_where(Expr::col(U::TwoFactorEnabled).eq(false))
            .and_where(Expr::exists(elevated).not()),
    )
}
pub(super) fn now(db: DbBackend) -> Statement {
    let seconds = match db {
        DbBackend::Postgres => Func::cust("date_part")
            .arg("epoch")
            .arg(Func::cust("clock_timestamp")),
        DbBackend::MySql => Func::cust("unix_timestamp").arg(Func::cust("now").arg(3i64)),
        _ => Func::cust("unixepoch").arg("subsec"),
    };
    let ms = Expr::from(seconds).mul(1000i64);
    let value = match db {
        DbBackend::Postgres => Expr::from(Func::cust("floor").arg(ms)).cast_as("bigint"),
        DbBackend::MySql => ms.cast_as("signed"),
        _ => ms.cast_as("integer"),
    };
    db.build(Query::select().expr(value))
}
