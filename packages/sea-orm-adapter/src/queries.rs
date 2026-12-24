use super::{account, eligible_session, human_member, user};
use account::Column as A;
use eligible_session::Column as E;
use human_member::Column as M;
use sea_orm::{
    Condition, DbBackend, JoinType, QueryOrder, QuerySelect, QueryTrait, Statement,
    entity::prelude::*, sea_query::ExprTrait,
};
use user::Column as U;

pub mod admin;
pub mod factors;
pub mod keys;
pub mod org;
pub mod passkeys;
pub mod phone;
pub mod system;
mod writes;
pub use writes::*;

fn users(managed: bool) -> Select<user::Entity> {
    let mut q = user::Entity::find();
    // Standalone has an auth_user view for optional plugin columns.
    if !managed {
        QueryTrait::query(&mut q)
            .from_clear()
            .from_as("auth_user", "user");
    }
    q
}

fn member_account(managed: bool, org: Option<&str>) -> Select<user::Entity> {
    let members = human_member::Entity::find()
        .select_only()
        .column(M::UserId)
        .apply_if(org, |q, id| q.filter(M::OrganizationId.eq(id)));
    users(managed)
        .filter(U::Id.in_subquery(members.into_query()))
        .filter(U::Role.is_in(["user", "admin", "superadmin"]))
}

fn ban_filter(q: Select<user::Entity>, now: i64) -> Select<user::Entity> {
    q.filter(Condition::any().add(U::Banned.eq(false)).add(U::BanExpires.lte(now)))
}

fn human(managed: bool, now: i64, org: Option<&str>) -> Select<user::Entity> {
    ban_filter(member_account(managed, org), now)
}

pub fn login(db: DbBackend, managed: bool, username: &str, now: i64) -> Statement {
    let accounts = user::Entity::belongs_to(account::Entity)
        .from(U::Id)
        .to(A::UserId);
    member_account(managed, None)
        .apply_if(managed.then_some(now), ban_filter)
        .join(JoinType::InnerJoin, accounts.into())
        .column(A::Password)
        .filter(U::Username.eq(username))
        .filter(A::ProviderId.eq("credential"))
        .filter(A::AccountId.into_expr().equals((user::Entity, U::Id)))
        .build(db)
}

pub fn by_id(db: DbBackend, managed: bool, id: &str, now: i64) -> Statement {
    human(managed, now, None).filter(U::Id.eq(id)).build(db)
}

pub fn preferred(db: DbBackend, user: &str) -> Statement {
    human_member::Entity::find()
        .select_only()
        .columns([M::OrganizationId, M::Home])
        .filter(M::UserId.eq(user))
        .order_by_desc(M::Home)
        .order_by_asc(M::CreatedAt)
        .order_by_asc(M::Id)
        .limit(1)
        .build(db)
}

pub fn lookup(db: DbBackend, managed: bool, digest: &str, now: i64) -> Statement {
    let sessions = user::Entity::belongs_to(eligible_session::Entity)
        .from(U::Id)
        .to(E::UserId);
    users(managed)
        .join(JoinType::InnerJoin, sessions.into())
        .column_as(E::Id, "sessionId")
        .columns([E::ExpiresAt, E::ActiveOrganizationId, E::Home])
        .column_as(E::CreatedAt, "sessionCreated")
        .column_as(E::UpdatedAt, "sessionUpdated")
        .columns([E::IpAddress, E::UserAgent])
        .filter(E::Token.eq(digest))
        .filter(E::ExpiresAt.gt(now))
        .filter(E::AllowedFrom.lte(now))
        .build(db)
}

pub fn credential(db: DbBackend, user: &str) -> Statement {
    account::Entity::find()
        .select_only()
        .column(A::Password)
        .filter(A::ProviderId.eq("credential"))
        .filter(A::UserId.eq(user))
        .filter(A::AccountId.eq(user))
        .build(db)
}
