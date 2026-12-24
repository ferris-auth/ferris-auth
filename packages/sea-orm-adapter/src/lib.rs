//! SeaORM query plans. The application retains connection and transaction ownership.
pub use sea_orm::StatementBuilder;
pub use sea_orm::sea_query;
mod account;
mod bind;
mod eligible_session;
pub mod executor;
mod host;
mod human_member;
pub mod queries;
mod session;
mod user;

use auth_core::storage::Operation;
use sea_orm::{DbBackend, Statement};

#[derive(Clone, Copy, Default)]
pub struct SeaOrmAdapter;

impl SeaOrmAdapter {
    pub fn statement(self, db: DbBackend, op: Operation<'_>) -> Statement {
        use Operation::*;
        use queries::*;
        match op {
            Admin(q) => admin::build(db, q),
            Factors(q) => factors::build(db, q),
            Passkeys(q) => passkeys::build(db, q),
            Phone(q) => phone::build(db, q),
            Org(q) => org::build(db, q),
            Keys(q) => keys::build(db, q),
            System(q) => system::build(db, q),
            Login(m, name, t) => login(db, m, name, Some(t)),
            StandaloneAdminLogin(name) => login(db, false, name, None),
            ById(m, id, t) => by_id(db, m, id, t),
            Credential(id) => credential(db, id),
            Preferred(id) => preferred(db, id),
            Lookup(m, d, t) => lookup(db, m, d, t),
            Issue(m, s) => issue(db, m, s),
            Expire(t, prev) => expire(db, t, prev),
            Logout(d) => logout(db, d),
            RevokeOthers(u, k) => revoke_others(db, u, k),
            Password {
                user,
                keep,
                old,
                new,
                now,
            } => password(db, user, keep, old, new, now),
        }
    }
    pub fn libsql(self, op: Operation<'_>) -> libsql::Result<(String, Vec<libsql::Value>)> {
        bind::parts(self.statement(DbBackend::Sqlite, op))
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod binary;
