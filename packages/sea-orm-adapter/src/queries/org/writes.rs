use super::*;
use sea_orm::sea_query::OnConflict;

pub(super) fn clear(db: DbBackend, user: &str, org: &str) -> Statement {
    let teams = Query::select()
        .column(Id)
        .from(Team)
        .and_where(Expr::col(OrganizationId).eq(org))
        .to_owned();
    db.build(
        Query::delete()
            .from_table(TeamMember)
            .and_where(Expr::col(UserId).eq(user))
            .and_where(Expr::col(TeamId).in_subquery(teams)),
    )
}
pub(super) fn create(db: DbBackend, id: &str, name: &str, slug: &str, t: i64) -> Statement {
    db.build(
        Query::insert()
            .into_table(Organization)
            .columns([Id, Name, Slug, CreatedAt])
            .values_panic([id.into(), name.into(), slug.into(), t.into()]),
    )
}
pub(super) fn owner(db: DbBackend, id: &str, org: &str, user: &str, t: i64) -> Statement {
    db.build(
        Query::insert()
            .into_table(Member)
            .columns([Id, OrganizationId, UserId, Role, CreatedAt])
            .values_panic([id.into(), org.into(), user.into(), "owner".into(), t.into()]),
    )
}
pub(super) fn new_team(
    db: DbBackend,
    id: &str,
    org: &str,
    name: &str,
    t: i64,
    updated: Option<i64>,
) -> Statement {
    db.build(
        Query::insert()
            .into_table(Team)
            .columns([Id, OrganizationId, Name, CreatedAt, UpdatedAt, MemberCount])
            .values_panic([
                id.into(),
                org.into(),
                name.into(),
                t.into(),
                updated.into(),
                0i64.into(),
            ]),
    )
}
pub(super) fn add(db: DbBackend, id: &str, team: &str, user: &str, key: &str, t: i64) -> Statement {
    db.build(
        Query::insert()
            .into_table(TeamMember)
            .columns([Id, TeamId, UserId, MembershipKey, CreatedAt])
            .values_panic([id.into(), team.into(), user.into(), key.into(), t.into()])
            .on_conflict(OnConflict::new().do_nothing_on([Id]).to_owned()),
    )
}
pub(super) fn rename(db: DbBackend, name: &str, t: i64, team: &str, org: &str) -> Statement {
    db.build(
        Query::update()
            .table(Team)
            .value(Name, name)
            .value(UpdatedAt, t)
            .and_where(Expr::col(Id).eq(team))
            .and_where(Expr::col(OrganizationId).eq(org)),
    )
}
pub(super) fn clear_active(db: DbBackend, user: &str, team: &str, org: &str) -> Statement {
    db.build(
        Query::update()
            .table(Session)
            .value(ActiveTeamId, Option::<String>::None)
            .and_where(Expr::col(UserId).eq(user))
            .and_where(Expr::col(ActiveTeamId).eq(team))
            .and_where(Expr::col(ActiveOrganizationId).eq(org)),
    )
}

pub(super) fn role(db: DbBackend, id: &str, org: &str, role: &str) -> Statement {
    db.build(
        Query::update()
            .table("member")
            .value("role", role)
            .and_where(Expr::col("id").eq(id))
            .and_where(Expr::col("organizationId").eq(org)),
    )
}
