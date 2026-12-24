use super::*;
use auth_core::storage::org::lifecycle::Change::{self, *};
use sea_orm::JoinType;

pub(super) fn build(db: DbBackend, change: Change<'_>) -> Statement {
    match change {
        Active(s, u, o, t) => db.build(
            Query::select()
                .column(ActiveTeamId)
                .from(EligibleSession)
                .and_where(Expr::col(Id).eq(s))
                .and_where(Expr::col(UserId).eq(u))
                .and_where(Expr::col(ActiveOrganizationId).eq(o))
                .and_where(Expr::col(ExpiresAt).gt(t))
                .and_where(Expr::col(AllowedFrom).lte(t)),
        ),
        TeamHint(s, u, o, t) => db.build(
            Query::select()
                .column(("session_team_hint", "teamId"))
                .from("session_team_hint")
                .join(
                    JoinType::InnerJoin,
                    EligibleSession,
                    Expr::col(("session_team_hint", "sessionId")).equals((EligibleSession, Id)),
                )
                .and_where(Expr::col((EligibleSession, Id)).eq(s))
                .and_where(Expr::col((EligibleSession, UserId)).eq(u))
                .and_where(Expr::col((EligibleSession, ActiveOrganizationId)).eq(o))
                .and_where(Expr::col(("session_team_hint", OrganizationId)).eq(o))
                .and_where(Expr::col((EligibleSession, ActiveTeamId)).is_null())
                .and_where(Expr::col((EligibleSession, ExpiresAt)).gt(t))
                .and_where(Expr::col((EligibleSession, AllowedFrom)).lte(t)),
        ),
        ClearTeamHint(s) => db.build(
            Query::delete()
                .from_table("session_team_hint")
                .and_where(Expr::col("sessionId").eq(s)),
        ),
        Choose(s, u, o, team, t) => db.build(
            Query::update()
                .table(Session)
                .value(ActiveTeamId, team)
                .value(UpdatedAt, t)
                .and_where(Expr::col(Id).eq(s))
                .and_where(Expr::col(UserId).eq(u))
                .and_where(Expr::col(ActiveOrganizationId).eq(o)),
        ),
        Edit {
            org,
            name,
            slug,
            logo,
            metadata,
        } => db.build(
            Query::update()
                .table(Organization)
                .value(Name, name)
                .value(Slug, slug)
                .value(Logo, logo)
                .value(Metadata, metadata)
                .and_where(Expr::col(Id).eq(org)),
        ),
        Delete(org) => {
            let other = Query::select()
                .column(OrganizationId)
                .from("auth_install")
                .and_where(Expr::col(OrganizationId).ne(org))
                .to_owned();
            db.build(
                Query::delete()
                    .from_table(Organization)
                    .and_where(Expr::col(Id).eq(org))
                    .and_where(Expr::exists(other)),
            )
        }
        AddMember {
            id,
            org,
            user,
            role,
            at,
        } => db.build(
            Query::insert()
                .into_table(Member)
                .columns([Id, OrganizationId, UserId, Role, CreatedAt])
                .values_panic([id.into(), org.into(), user.into(), role.into(), at.into()]),
        ),
        Size(org) => db.build(
            Query::select()
                .expr(Expr::col(Id).count())
                .from(Member)
                .and_where(Expr::col(OrganizationId).eq(org)),
        ),
    }
}
