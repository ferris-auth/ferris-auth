use sea_orm::{
    DbBackend, Statement,
    sea_query::{Expr, ExprTrait, Query},
};

pub(super) fn username(
    db: DbBackend,
    id: &str,
    name: Option<&str>,
    display: Option<&str>,
    now: i64,
) -> Statement {
    let mut update = Query::update();
    update
        .table("user")
        .value("updatedAt", now)
        .and_where(Expr::col("id").eq(id))
        .and_where(Expr::col("role").is_in(["user", "admin", "superadmin"]));
    if let Some(name) = name {
        update.value("username", name);
    }
    if let Some(display) = display {
        update.value("displayUsername", display);
    }
    db.build(&update)
}
