use super::*;
use auth_core::storage::org::lifecycle::Change::{self, *};

pub(super) fn build(db: DbBackend, change: Change<'_>) -> Statement {
    match change {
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
