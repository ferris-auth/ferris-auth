//! Builder-selected statement compiler. Never fall back after an adapter error.
mod direct;
mod fields;
mod run;
pub(crate) use fields::Fields;
#[cfg(feature = "sea-orm")]
#[path = "sea-orm-adapter/mod.rs"]
pub mod sea_orm_adapter;
#[cfg(feature = "sea-orm")]
pub use sea_orm_adapter::SeaOrmAdapter;

pub(crate) use auth_core::storage::{NewSession, Operation};
use libsql::{Connection, Result, Value};

#[derive(Clone, Copy, Default)]
pub enum Adapter {
    #[default]
    LibSql,
    #[cfg(feature = "sea-orm")]
    SeaOrm(SeaOrmAdapter),
}

impl Adapter {
    pub(crate) fn parts(self, op: Operation<'_>) -> Result<(String, Vec<Value>)> {
        match self {
            Self::LibSql => direct::build(op),
            #[cfg(feature = "sea-orm")]
            Self::SeaOrm(a) => a.libsql(op),
        }
    }

    /// Pass to the API-key crate for server-only verification on this adapter.
    pub fn key_compiler(self) -> impl auth_api_key::Compiler {
        move |op: auth_core::storage::keys::Op<'_>| self.parts(Operation::Keys(op))
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::LibSql => "libsql",
            #[cfg(feature = "sea-orm")]
            Self::SeaOrm(_) => "sea-orm",
        }
    }

    /// Server-only credential recheck. Never serialize, log or cache the result.
    pub async fn credential(self, db: &Connection, user: &str) -> Result<Option<String>> {
        self.one(db, Operation::Credential(user), |r| r.text("password"))
            .await
    }
    pub async fn preferred(self, db: &Connection, user: &str) -> Result<Option<(String, bool)>> {
        self.one(db, Operation::Preferred(user), |r| {
            Ok((r.text("organizationId")?, r.flag("home")?))
        })
        .await
    }
}

pub use crate::auth::principal::{ActiveSession, Human, Principal};
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) fn selected() -> Adapter {
    #[cfg(feature = "sea-orm")]
    return SeaOrmAdapter.into();
    #[cfg(not(feature = "sea-orm"))]
    return Adapter::LibSql;
}
