mod admin;
use auth_core::storage::system::Op;
use sea_orm::{
    DbBackend, Statement,
    sea_query::{Expr, ExprTrait, Query},
};

pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    use Op::*;
    match op {
        ReadUnselected { digest, now, teams, factors } => {
            super::unselected::lookup(db, digest, now, teams, factors)
        }
        ChangeSelection { session,user,target,at } => super::unselected::change(db,session,user,target,at),
        LastLogin { method, digest, now } => db.build(
            Query::update().table("user").value("lastLoginMethod", method).and_where(
                Expr::col("id").in_subquery(
                    Query::select().column("userId").from("eligible_session")
                        .and_where(Expr::col("token").eq(digest))
                        .and_where(Expr::col("expiresAt").gt(now))
                        .and_where(Expr::col("allowedFrom").lte(now))
                        .to_owned(),
                ),
            ),
        ),
        ReadMarkers => db.build(
            Query::select().column("version").from("auth_schema").limit(2),
        ),
        Marker(v) => db.build(
            Query::select()
                .column("version")
                .from("auth_schema")
                .and_where(Expr::col("version").eq(v)),
        ),
        SaveMarker(v) => db.build(
            Query::insert()
                .into_table("auth_schema")
                .columns(["version"])
                .values_panic([v.into()]),
        ),
        Admin {
            id,
            email,
            name,
            now,
        } => admin::insert(db, id, email, name, now),
        Credential {
            id,
            user,
            hash,
            now,
        } => db.build(
            Query::insert()
                .into_table("account")
                .columns([
                    "id",
                    "userId",
                    "accountId",
                    "providerId",
                    "password",
                    "createdAt",
                    "updatedAt",
                ])
                .values_panic([
                    id.into(),
                    user.into(),
                    user.into(),
                    "credential".into(),
                    hash.into(),
                    now.into(),
                    now.into(),
                ]),
        ),
        Organization(org, t) => db.build(
            Query::insert()
                .into_table("organization")
                .columns(["id", "name", "slug", "createdAt"])
                .values_panic([org.into(), "Home".into(), "home".into(), t.into()]),
        ),
        Owner { id, user, org, now } => db.build(
            Query::insert()
                .into_table("member")
                .columns(["id", "userId", "organizationId", "role", "createdAt"])
                .values_panic([
                    id.into(),
                    user.into(),
                    org.into(),
                    "owner".into(),
                    now.into(),
                ]),
        ),
        Home(org) => db.build(
            Query::update()
                .table("auth_install")
                .value("organizationId", org)
                .and_where(Expr::col("version").eq("auth-v1"))
                .and_where(Expr::col("organizationId").is_null()),
        ),
        Proof(session, user) => db.build(
            Query::insert()
                .into_table("factor_session")
                .columns(["sessionId", "userId"])
                .values_panic([session.into(), user.into()]),
        ),
        Probe(p) => {
            let mut q = Query::select();
            for &(table, fields) in p.sources() {
                q.from(table);
                for &name in fields {
                    q.column((table, name));
                }
            }
            db.build(q.limit(0))
        }
    }
}
