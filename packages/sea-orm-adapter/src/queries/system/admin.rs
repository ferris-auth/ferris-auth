use super::*;

pub(super) fn insert(db: DbBackend, id: &str, email: &str, name: &str, now: i64) -> Statement {
    let any = Query::select().column("id").from("user").to_owned();
    let ready = Query::select()
        .column("version")
        .from("auth_install")
        .and_where(Expr::col("organizationId").is_null())
        .to_owned();
    let source = Query::select()
        .exprs([
            Expr::val(id),
            Expr::val("System administrator"),
            Expr::val(email),
            Expr::val(false),
            Expr::val("superadmin"),
            Expr::val(now),
            Expr::val(now),
            Expr::val(name),
            Expr::val(name),
        ])
        .and_where(Expr::exists(any).not())
        .and_where(Expr::exists(ready))
        .to_owned();
    db.build(
        Query::insert()
            .into_table("user")
            .columns([
                "id",
                "name",
                "email",
                "emailVerified",
                "role",
                "createdAt",
                "updatedAt",
                "username",
                "displayUsername",
            ])
            .select_from(source)
            .expect("nine fixed user columns"),
    )
}
