use super::*;
use auth_core::storage::org::invitations::Invitations::{
    self as Task, Extend, Inbox, InsertDraft, One, Recipient, Resolve, Tenant,
};

pub(super) fn build(db: DbBackend, op: Task<'_>) -> Statement {
    match op {
        Recipient(user) => db.build(
            Query::select()
                .columns(["email", "emailVerified"])
                .from(User)
                .and_where(Expr::col(Id).eq(user)),
        ),
        Tenant(org) => db.build(
            Query::select()
                .columns([Name, Slug])
                .from(super::Organization)
                .and_where(Expr::col(Id).eq(org)),
        ),
        One(id, teams) => db.build(query(teams).and_where(Expr::col(Id).eq(id))),
        Inbox(email, teams) => db.build(
            query(teams)
                .and_where(Expr::col(Email).eq(email))
                .and_where(Expr::col("status").eq("pending"))
                .order_by(Id, Order::Asc),
        ),
        InsertDraft(d) => {
            let mut cols = vec![
                "id",
                "organizationId",
                "inviterId",
                "email",
                "role",
                "createdAt",
                "expiresAt",
                "status",
            ];
            let mut args: Vec<Expr> = vec![
                d.id.into(),
                d.org.into(),
                d.inviter.into(),
                d.email.into(),
                d.role.into(),
                d.at.into(),
                d.expires.into(),
                "pending".into(),
            ];
            if let Some(team) = d.team {
                cols.push("teamId");
                args.push(team.into());
            }
            db.build(
                Query::insert()
                    .into_table("invitation")
                    .columns(cols)
                    .values_panic(args),
            )
        }
        Resolve(id, org, status) => db.build(pending(id, org).value("status", status)),
        Extend(id, org, expires) => db.build(pending(id, org).value(ExpiresAt, expires)),
    }
}

fn query(teams: bool) -> sea_orm::sea_query::SelectStatement {
    let mut q = Query::select();
    q.from("invitation").columns([
        "id",
        "email",
        "role",
        "status",
        "inviterId",
        "createdAt",
        "expiresAt",
        "organizationId",
    ]);
    if teams {
        q.column(TeamId);
    }
    q
}

fn pending(id: &str, org: &str) -> sea_orm::sea_query::UpdateStatement {
    let mut q = Query::update();
    q.table("invitation")
        .and_where(Expr::col(Id).eq(id))
        .and_where(Expr::col(OrganizationId).eq(org))
        .and_where(Expr::col("status").eq("pending"));
    q
}
