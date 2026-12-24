use super::org::{columns::Col::*, read};
use auth_core::storage::keys::{NewKey, Op};
use sea_orm::{
    DbBackend, Statement,
    sea_query::{Cond, Expr, ExprTrait, JoinType::InnerJoin, Order, Query},
};

mod insert;
mod manage;
#[cfg(test)]
mod tests;
mod verify;
mod policy;

pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    match op {
        Op::Actor(id, t) => read::actor(db, id, t),
        Op::Role(user, org) => read::role(db, user, org),
        Op::Check(digest, c, org) => verify::check(db, digest, c, org),
        Op::Inspect(_) | Op::Configure { .. } | Op::Refill { .. } => policy::build(db, op),
        Op::Debit {
            next,
            now,
            id,
            prior,
            remaining,
        } => verify::debit(db, next, now, id, prior, remaining),
        Op::Create(k) => insert::create(db, k),
        Op::Scope(id, org, user) => db.build(
            Query::insert()
                .into_table(KeyScope)
                .columns([KeyId, OrganizationId, IssuerId])
                .values_panic([id.into(), org.into(), user.into()]),
        ),
        Op::Delete(id, c, r, org, user) => delete(db, id, c, r, org, user),
        Op::List(c, r, org, user) => db.build(
            Query::select()
                .column((Apikey, Id))
                .from(Apikey)
                .join(InnerJoin, KeyScope, Expr::col(KeyId).equals((Apikey, Id)))
                .and_where(Expr::col(ConfigId).eq(c))
                .and_where(Expr::col(ReferenceId).eq(r))
                .and_where(Expr::col(OrganizationId).eq(org))
                .cond_where(scope(user))
                .order_by((Apikey, Id), Order::Asc),
        ),
        Op::Owned(id,c,r,o,u)=>manage::owned(db,id,c,r,o,u),
        Op::Edit(id,n,d,t)=>manage::edit(db,id,n,d,t),
        Op::Expired(t)=>db.build(Query::delete().from_table(Apikey).and_where(Expr::col(ExpiresAt).lte(t))),
        Op::Output(id) => db.build(
            Query::select()
                .columns([
                    Id,
                    Name,
                    Start,
                    ConfigId,
                    ReferenceId,
                    Enabled,
                    ExpiresAt,
                    CreatedAt,
                    UpdatedAt,
                    RequestCount,
                    LastRequest,
                    Permissions,
                    RateLimitEnabled,
                    RateLimitTimeWindow,
                    RateLimitMax,
                    Remaining,
                ])
                .from(Apikey)
                .and_where(Expr::col(Id).eq(id)),
        ),
    }
}
fn scope(user: &str) -> Cond {
    Cond::any()
        .add(Expr::col((Apikey, ConfigId)).eq("organization"))
        .add(Expr::col(IssuerId).eq(user))
}
fn delete(db: DbBackend, id: &str, c: &str, r: &str, org: &str, user: &str) -> Statement {
    let scoped = Query::select()
        .column(KeyId)
        .from(KeyScope)
        .and_where(Expr::col(KeyId).equals((Apikey, Id)))
        .and_where(Expr::col(OrganizationId).eq(org))
        .cond_where(scope(user))
        .to_owned();
    let owner = Query::select()
        .column(UserId)
        .from(Member)
        .and_where(Expr::col(OrganizationId).equals((Apikey, ReferenceId)))
        .and_where(Expr::col(UserId).eq(user))
        .and_where(Expr::col(Role).eq("owner"))
        .to_owned();
    db.build(
        Query::delete()
            .from_table(Apikey)
            .and_where(Expr::col(Id).eq(id))
            .and_where(Expr::col(ConfigId).eq(c))
            .and_where(Expr::col(ReferenceId).eq(r))
            .and_where(Expr::exists(scoped))
            .cond_where(
                Cond::any()
                    .add(Expr::col(ConfigId).eq("user"))
                    .add(Expr::exists(owner)),
            ),
    )
}
