use super::*;

pub(super) fn list(db: DbBackend, org: &str, teams: bool) -> Statement {
    let mut q = Query::select();
    q.columns([
        "id",
        "email",
        "role",
        "status",
        "inviterId",
        "createdAt",
        "expiresAt",
    ]);
    if teams {
        q.column("teamId");
    }
    db.build(
        q.from("invitation")
            .and_where(Expr::col("organizationId").eq(org))
            .order_by("id", Order::Asc),
    )
}
