use super::*;
use auth_core::storage::admin::{SESSION_FIELDS, actions::Action};

pub(super) fn build(db: DbBackend, op: Action<'_>) -> Statement {
    let col = |name: &'static str| Expr::col(name);
    match op {
        Action::Delete(id) => {
            db.build(
                Query::delete()
                    .from_table("user")
                    .and_where(col("id").eq(id))
                    .and_where(col("role").eq("user"))
                    .and_where(col("id").not_in_subquery(
                        Query::select().column("userId").from("member").to_owned(),
                    ))
                    .and_where(
                        col("id").not_in_subquery(
                            Query::select()
                                .column("inviterId")
                                .from("invitation")
                                .to_owned(),
                        ),
                    ),
            )
        }
        Action::Username(id, name, display) => db.build(
            Query::update()
                .table("user")
                .value("username", name)
                .value("displayUsername", display)
                .and_where(col("id").eq(id))
                .and_where(col("role").is_in(["user", "admin", "superadmin"])),
        ),
        Action::Accounts(id) => db.build(
            Query::delete()
                .from_table("account")
                .and_where(col("userId").eq(id)),
        ),
        Action::Member(id, org) => db.build(
            Query::select()
                .column("id")
                .from("human_member")
                .and_where(col("userId").eq(id))
                .and_where(col("organizationId").eq(org))
                .and_where(col("role").eq("member")),
        ),
        Action::Start {
            id,
            token,
            actor,
            target,
            org,
            now,
            expires,
        } => db.build(
            Query::insert()
                .into_table("session")
                .columns([
                    "id",
                    "token",
                    "impersonatedBy",
                    "userId",
                    "activeOrganizationId",
                    "createdAt",
                    "updatedAt",
                    "expiresAt",
                ])
                .values_panic([
                    id.into(),
                    token.into(),
                    actor.into(),
                    target.into(),
                    org.into(),
                    now.into(),
                    now.into(),
                    expires.into(),
                ]),
        ),
        Action::View(token, actor, org, now) => db.build(
            Query::select()
                .columns(SESSION_FIELDS)
                .from("session")
                .and_where(col("token").eq(token))
                .and_where(col("impersonatedBy").eq(actor))
                .and_where(col("activeOrganizationId").eq(org))
                .and_where(col("expiresAt").gt(now)),
        ),
    }
}
