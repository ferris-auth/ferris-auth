use super::*;

pub(super) fn owned(
    db: DbBackend,
    id: &str,
    config: &str,
    reference: &str,
    org: &str,
    user: &str,
) -> Statement {
    db.build(
        Query::select()
            .column((Apikey, Id))
            .from(Apikey)
            .join(InnerJoin, KeyScope, Expr::col(KeyId).equals((Apikey, Id)))
            .and_where(Expr::col((Apikey, Id)).eq(id))
            .and_where(Expr::col(ConfigId).eq(config))
            .and_where(Expr::col(ReferenceId).eq(reference))
            .and_where(Expr::col(OrganizationId).eq(org))
            .cond_where(scope(user)),
    )
}
pub(super) fn edit(db: DbBackend, id: &str, name: Option<&str>, disabled: bool, time: i64) -> Statement {
    let mut q = Query::update();
    q.table(Apikey)
        .value(UpdatedAt, time)
        .and_where(Expr::col(Id).eq(id));
    if let Some(name) = name {
        q.value(Name, name);
    }
    if disabled {
        q.value(Enabled, false);
    }
    db.build(&q)
}
