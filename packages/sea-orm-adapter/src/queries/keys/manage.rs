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

pub(super) fn switch_manual(db: DbBackend, id: &str, enable: bool, at: i64) -> Statement {
    let issuers = super::eligibility::eligible(db).column((Apikey, Id)).to_owned();
    let mut q = Query::update();
    q.table(Apikey)
        .value(Enabled, enable)
        .value(UpdatedAt, at)
        .and_where(Expr::col(Id).eq(id))
        .and_where(Expr::col(Id).in_subquery(issuers))
        .and_where(Expr::col(ExpiresAt).gt(at));
    if enable {
        let mark = Query::select()
            .column(KeyId)
            .from("key_manual_disable")
            .and_where(Expr::col(KeyId).eq(id))
            .to_owned();
        q.cond_where(
            Cond::any().add(Expr::col(Enabled).eq(true)).add(
                Cond::all().add(Expr::col(Enabled).eq(false)).add(Expr::exists(mark)),
            ),
        );
    } else {
        q.and_where(Expr::col(Enabled).eq(true));
    }
    db.build(&q)
}

pub(super) fn mark_manual(db: DbBackend, id: &str) -> Statement {
    db.build(Query::insert().into_table("key_manual_disable")
        .columns([KeyId]).values_panic([id.into()]))
}
